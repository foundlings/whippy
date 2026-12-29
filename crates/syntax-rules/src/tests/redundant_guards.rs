use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};
#[test]
fn reports_literal_equality_on_primitive_match_binding() {
    let tree = SourceFile::parse("fn f(x: u8) { match 1u8 { n if n == 1 => (), _ => () } match x { n if n > 1 => (), _ => () } }", Edition::Edition2021).tree();
    let found = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .count();
    assert_eq!(found, 1);
}
