use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn same_collection_and_direct_shape() {
    let source = SourceFile::parse(
        "fn f(mut xs: Vec<i32>, mut ys: Vec<i32>) { if xs.last().is_some_and(|x| *x > 0) { ys.pop().unwrap(); } if xs.last().is_some_and(|x| *x > 0) { xs.pop().unwrap(); } }",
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
