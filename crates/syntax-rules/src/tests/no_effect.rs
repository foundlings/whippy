use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_pure_value_and_quiets_calls() {
    let parsed = SourceFile::parse(
        "fn f() { 1; side_effect(); } fn side_effect() {}",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let constructors = crate::discarded_expression::Constructors::default();
    let found: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| crate::discarded_expression::Discard::lower(&node, &constructors))
        .filter_map(|value| super::check(&value))
        .collect();
    assert_eq!(found.len(), 1);
}
