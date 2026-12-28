use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn direct_equality_only() {
    let source = SourceFile::parse(
        "fn f(xs: &[u8], n: u8) { xs.iter().any(|x| *x == n); xs.iter().any(|x| x > &n); }",
        Edition::Edition2024,
    );
    let sites: Vec<_> = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| check(&node))
        .collect();
    assert_eq!(sites.len(), 1);
}
