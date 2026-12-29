use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn requires_hash_and_both_written_borrow_implementations() {
    let tree = SourceFile::parse("struct S; impl std::hash::Hash for S {} impl std::borrow::Borrow<str> for S { fn borrow(&self) -> &str { \"\" } } impl std::borrow::Borrow<[u8]> for S { fn borrow(&self) -> &[u8] { &[] } }", Edition::CURRENT).tree();
    assert_eq!(
        tree.syntax()
            .descendants()
            .filter_map(|node| super::check(&node))
            .count(),
        1
    );
}
