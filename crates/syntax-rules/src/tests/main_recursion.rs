use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn reports_direct_entry_point_call() {
    let parsed = SourceFile::parse("fn main() { main(); }", Edition::Edition2024);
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
fn skips_other_functions() {
    let parsed = SourceFile::parse(
        "fn main() { helper(); } fn helper() { main(); }",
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
