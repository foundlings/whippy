use super::lower;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn matching_option_bindings_only() {
    let source = SourceFile::parse(
        "fn maybe(x: i32) -> Option<i32> { Some(x) } fn other(x: i32) -> Option<i32> { Some(x) } fn f(xs: &[i32]) { xs.iter().filter(|x| maybe(**x).is_some()).map(|x| maybe(*x).unwrap()); xs.iter().filter(|x| maybe(**x).is_some()).map(|y| maybe(*y).unwrap()); xs.iter().filter(|x| maybe(**x).is_some()).map(|x| other(*x).unwrap()); }",
        Edition::Edition2024,
    );
    let sites: Vec<_> = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| lower(&call))
        .collect();
    assert_eq!(sites.len(), 2);
    for site in sites {
        assert!(site.check(&whippy_evidence::Facts::default()).is_none());
    }
}
