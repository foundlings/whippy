use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn loops_need_every_reachable_path_to_leave() {
    let source = "fn f() {
        loop { if ready { return; } else { break; } }
        loop { if ready { continue; } break; }
        loop { let Some(result) = value else { continue }; break; }
        loop { 'scope: { break 'scope; return; } }
        loop { if ready { break; } }
        for item in items { break; }
    }";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    let spans: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|candidate| {
            parsed
                .tree()
                .syntax()
                .text()
                .slice(candidate.range)
                .to_string()
        })
        .collect();
    assert_eq!(
        spans,
        [
            "loop { if ready { return; } else { break; } }",
            "for item in items { break; }",
        ]
    );
}

#[test]
fn breaks_are_relative_to_the_loop_being_checked() {
    let source = "fn f(ready: bool) {
        'scope: { for _ in 0..2 { break 'scope; } }
        'block: { 'inner: loop { if ready { break 'inner; } else { break 'block; } } }
        'outer: for _ in 0..2 { loop { break 'outer; } return; }
        for _ in 0..2 { 'local: loop { break 'local; } return; }
        loop { 'inside: { break 'inside; } }
        'same: { loop { 'same: { break 'same; } } }
        'again: loop { loop { continue 'again; } return; }
        'end: { loop { if ready { break 'end; } } }
        loop { loop {} }
        loop { loop { break; } }
        loop { while ready {} }
        loop { for _ in 0..2 {} }
        loop { loop { transfer!(); } }
        loop { break 'unknown; }
        loop { loop { break 'unknown; } return; }
        loop { 'skip: { loop { break 'skip; } return; } }
    }";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let spans: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(
        spans,
        [
            "for _ in 0..2 { break 'scope; }",
            "'inner: loop { if ready { break 'inner; } else { break 'block; } }",
            "'outer: for _ in 0..2 { loop { break 'outer; } return; }",
            "loop { break 'outer; }",
            "for _ in 0..2 { 'local: loop { break 'local; } return; }",
            "'local: loop { break 'local; }",
            "loop { continue 'again; }",
            "loop { loop {} }",
            "loop { break; }",
            "loop { break 'skip; }",
        ]
    );
}

#[test]
fn deferred_queries_skip_iterators_closures_and_unreachable_calls()
-> Result<(), std::num::TryFromIntError> {
    let source = "fn run() {
        for _ in build(vec![1]) {
            let _ = || other();
            inspect();
            continue;
            unreachable_call();
        }
    }";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .filter(|n| ra_ap_syntax::ast::ForExpr::can_cast(n.kind()))
        .find_map(|n| super::Site::lower(&n));
    let mut spans = Vec::new();
    for q in site.iter().flat_map(|s| &s.questions) {
        let range = usize::try_from(q.span.start)?..usize::try_from(q.span.end)?;
        spans.push(source.get(range));
    }
    assert_eq!(spans, [Some("inspect()")]);
    Ok(())
}
