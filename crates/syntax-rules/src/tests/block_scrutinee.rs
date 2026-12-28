use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};
#[test]
fn finds_direct_wrapped_scrutinees_only() {
    let tree = SourceFile::parse(
        "fn f(x: bool) { match { x } { _ => () } if let true = { x } {} match x { _ => () } }",
        Edition::Edition2021,
    )
    .tree();
    let found = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .count();
    assert_eq!(found, 2);
}
