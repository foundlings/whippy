use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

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
        .filter_map(|node| check(&node))
        .collect();
    assert_eq!(sites.len(), 2);
}
