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

#[test]
fn a_matching_mutable_input_or_generic_lifetime_blocks_the_finding() {
    let source = SourceFile::parse(
        "struct Holder<'a>(&'a u8); fn blocked<'a>(shared: &'a u8, mutable: &'a mut u8) -> &'a mut u8 { unsafe { unimplemented!() } } fn generic<'a>(value: Holder<'a>) -> &'a mut u8 { unsafe { unimplemented!() } }",
        Edition::CURRENT,
    );
    assert_eq!(
        source
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| check(&node))
            .count(),
        0
    );
}
