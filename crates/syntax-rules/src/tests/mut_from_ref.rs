use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn matches_named_lifetimes_and_unsafe_evidence() {
    let source = SourceFile::parse(
        "fn bad<'a>(value: &'a u8) -> &'a mut u8 { unsafe { unimplemented!() } }\
         fn unrelated<'a>(value: &'a u8, out: &'static mut u8) -> &'static mut u8 { unsafe { unimplemented!() } }\
         fn safe<'a>(value: &'a u8) -> &'a mut u8 { unimplemented!() }",
        Edition::CURRENT,
    );
    assert_eq!(
        source
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| check(&node))
            .count(),
        1
    );
}
