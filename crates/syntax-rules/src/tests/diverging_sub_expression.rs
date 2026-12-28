use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_visible_diverging_operands_only() {
    let parsed = SourceFile::parse(
        "fn f(value: bool) { value || return; value || true; }",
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
