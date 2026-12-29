use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn checks_next_signature_but_ignores_incompatible_and_trait_methods() {
    let tree = SourceFile::parse("pub struct S; impl S { pub fn next(&mut self) -> Option<u8> { None } fn next(&self) -> u8 { 0 } } trait T { fn next(&mut self) -> Option<u8>; }", Edition::CURRENT).tree();
    assert_eq!(
        tree.syntax()
            .descendants()
            .filter_map(|node| super::check(&node))
            .count(),
        1
    );
}
