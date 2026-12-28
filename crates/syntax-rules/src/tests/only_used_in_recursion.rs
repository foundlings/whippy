use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn reports_parameter_passed_unchanged_recursively() {
    let parsed = SourceFile::parse(
        "fn f(n: usize, carried: usize) { if n > 0 { f(n - 1, carried); } }",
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
fn skips_parameter_used_outside_recursion() {
    let parsed = SourceFile::parse(
        "fn f(n: usize, carried: usize) { let _ = carried; if n > 0 { f(n - 1, carried); } }",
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
