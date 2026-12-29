use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_logical_statement_only() {
    let parsed = SourceFile::parse(
        "fn f(left: bool, right: bool) { left && right; let _ = left || right; }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let found: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect();
    assert_eq!(found.len(), 1);
}
