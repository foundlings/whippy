use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn reports_partial_eq_self_comparison() {
    let parsed = SourceFile::parse(
        "struct A; impl PartialEq for A { fn eq(&self, other: &Self) -> bool { self == other } }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let found = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .count();
    assert_eq!(found, 1);
}

#[test]
fn skips_conditional_body() {
    let parsed = SourceFile::parse(
        "struct A; impl PartialEq for A { fn eq(&self, other: &Self) -> bool { if true { self == other } else { false } } }",
        Edition::Edition2024,
    );
    let found = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .count();
    assert_eq!(found, 0);
}
