use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn requires_the_nested_box_conversion() {
    let source = SourceFile::parse(
        "use std::ptr::NonNull; fn good() { let _ = unsafe { NonNull::new_unchecked(Box::into_raw(Box::new(1))) }; }\
         fn separate(pointer: *mut i32) { let _ = unsafe { NonNull::new_unchecked(pointer) }; }",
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
