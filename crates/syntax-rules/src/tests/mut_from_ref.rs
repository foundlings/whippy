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

#[test]
fn matches_elided_shared_receivers_and_single_inputs() {
    let source = SourceFile::parse(
        "struct Value; impl Value { fn receiver(&self) -> &mut Self { unsafe { unimplemented!() } } }\
         trait Convert { fn convert(value: &Value) -> &mut Value; }\
         impl Convert for Value { fn convert(value: &Value) -> &mut Value { unsafe { unimplemented!() } } }\
         fn input(value: &u8) -> &mut u8 { unsafe { unimplemented!() } }\
         unsafe fn unsafe_input(value: &u8) -> &mut u8 { unimplemented!() }\
         fn safe_input(value: &u8) -> &mut u8 { unimplemented!() }\
         unsafe fn mutable_input(output: &mut u8) -> &mut u8 { output }\
         unsafe fn unrelated<'a>(shared: &'a u8, output: &'static mut u8) -> &'static mut u8 { output }",
        Edition::CURRENT,
    );
    let findings = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| check(&node))
        .count();
    assert_eq!(findings, 4);
}
