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
