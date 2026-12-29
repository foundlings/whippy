use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};
#[test]
fn recognizes_empty_tuple_type_but_not_other_types() {
    let tree = SourceFile::parse(
        "fn f() -> () {} fn g() -> (u8,) { (1,) }",
        Edition::Edition2024,
    )
    .tree();
    let found = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .count();
    assert_eq!(found, 1);
}
