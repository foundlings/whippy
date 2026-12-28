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

#[test]
fn follows_a_local_binding_initializer_but_keeps_typed_pointers_quiet() {
    let source = SourceFile::parse(
        "use std::ffi::c_void; fn f() { let pointer = 1 as *mut c_void; let _ = unsafe { Box::from_raw(pointer) }; let typed = 1 as *mut i32; let _ = unsafe { Box::from_raw(typed) }; }",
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
