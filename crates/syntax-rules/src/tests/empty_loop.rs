use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn spans_written_forms() {
    let parsed = SourceFile::parse(
        r#"fn f() {
    #[deny(clippy::empty_loop)] 'idle: loop { /* comment */ }
    loop { ; }
    loop { break; }
    loop { work(); }
    loop { () }
    loop { work!(); }
    while true {}
}"#,
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let spans: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(spans, ["'idle: loop { /* comment */ }", "loop { ; }"]);
}
