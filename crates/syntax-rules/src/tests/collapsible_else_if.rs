use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn spans_written_forms() {
    let parsed = SourceFile::parse(
        r#"fn f(a: bool, b: bool) {
    if a {} else { (if b {} else {}) }
    if a {} else { if b {}; }
    if a {} else { call(); if b {} }
    if a {} else { /* preserve */ if b {} }
    if a {} else { #[cfg(test)] if b {} }
    if a { if b {} else {}; } else { if b {} else {} }
    if a { if b {} } else { if b {} else {} }
}"#,
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let spans: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::IfExpr::cast)
        .filter_map(|branch| super::check(&branch))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(
        spans,
        [
            "{ (if b {} else {}) }",
            "{ if b {}; }",
            "{ if b {} else {} }"
        ]
    );
}
