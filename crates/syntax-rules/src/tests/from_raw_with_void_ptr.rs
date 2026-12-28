use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_only_void_smart_pointer_raw_construction() {
    let source = SourceFile::parse(
        "use std::ffi::c_void; unsafe fn f(pointer: *mut c_void, typed: *mut i32) { let _ = Box::from_raw(pointer); let _ = Box::from_raw(typed); }",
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
