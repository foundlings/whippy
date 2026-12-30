use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn nested_patterns_need_the_same_fallback_and_unused_outer_binding() {
    let parsed = SourceFile::parse(
        "fn f() {
        match x { Some(a) => match a { Some(b) => b, _ => 0 }, _ => 0 }
        match x { Some(a) => match a { Some(b) => b, _ => 1 }, _ => 0 }
        match x { Some(a) => match a { Some(b) => a.unwrap_or(b), _ => 0 }, _ => 0 }
        if let Some(a) = x { if let Some(b) = a { use_value(b); } }
        if let Some(a) = x { if let Some(b) = a { println!(\"{a:?} {b}\"); } }
    }",
        Edition::Edition2024,
    );
    let spans: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node)?.check(None, None))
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
            "match a { Some(b) => b, _ => 0 }",
            "if let Some(b) = a { use_value(b); }",
        ]
    );
}

#[test]
fn guard_needs_a_matching_final_fallback_and_a_safe_condition() {
    let parsed = SourceFile::parse(
        "fn f() {
            match x { Some(n) => if n == 1 { n } else { 0 }, _ => 0 };
            match x { Some(n) => if n == 1 { n } else { 0 }, _ => 2 };
            match x { Some(n) => if n == 1 { n } else { 0 }, _ if b => 2, _ => 0 };
            match x { Some(n) => if consume(n) { use_it(); }, _ => () }
            match x { Some(n) => { work(); if n == 1 { use_it(); } }, _ => () }
        }",
        Edition::Edition2024,
    );
    let groups = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ra_ap_syntax::ast::MatchExpr::cast)
        .filter_map(|matching| super::guard(&matching))
        .map(|(candidate, edits)| {
            (
                parsed
                    .tree()
                    .syntax()
                    .text()
                    .slice(candidate.range)
                    .to_string(),
                edits.len(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(groups, [("if n == 1 { n } else { 0 }".to_owned(), 3)]);
}
