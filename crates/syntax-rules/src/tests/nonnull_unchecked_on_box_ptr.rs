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

#[test]
fn reports_the_unsafe_keyword_for_a_direct_empty_block() {
    let text = "use std::ptr::NonNull; fn f() { let _ = unsafe { NonNull::new_unchecked(Box::into_raw(Box::new(1))) }; }";
    let source = SourceFile::parse(
        text,
        Edition::CURRENT,
    );
    let start = source
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| check(&node))
        .map(|candidate| usize::from(candidate.range.start()));
    assert_eq!(start, text.find("unsafe"));
}
