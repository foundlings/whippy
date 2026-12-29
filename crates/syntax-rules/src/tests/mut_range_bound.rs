use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn reports_written_range_bound_mutation() {
    let parsed = SourceFile::parse(
        "fn f(mut end: usize) { for _ in 0..end { end += 1; } }",
        Edition::Edition2024,
    );
    let found: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| super::check(&node))
        .collect();
    assert_eq!(found.len(), 1);
}

#[test]
fn skips_immutable_endpoint() {
    let parsed = SourceFile::parse(
        "fn f(end: usize) { for _ in 0..end { let _ = end; } }",
        Edition::Edition2024,
    );
    let found: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| super::check(&node))
        .collect();
    assert!(found.is_empty());
}
