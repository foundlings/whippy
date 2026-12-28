use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn matching_option_bindings_only() {
    let source = SourceFile::parse(
        "fn f(xs: &[Option<u8>]) { xs.iter().filter(|x| x.is_some()).map(|x| x.unwrap()); xs.iter().filter(|x| x.is_some()).map(|y| y.unwrap()); }",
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
