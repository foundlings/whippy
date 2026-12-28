use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn requires_return_of_loop_binding() {
    let source = SourceFile::parse(
        "fn f(xs: &[i32]) { for x in xs { if *x > 0 { return Some(x); } } } fn g(xs: &[i32]) { for x in xs { if *x > 0 { return Some(&other); } } }",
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
