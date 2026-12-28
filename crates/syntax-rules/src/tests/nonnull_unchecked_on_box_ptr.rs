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
    let source = SourceFile::parse(text, Edition::CURRENT);
    let start = source
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| check(&node))
        .map(|candidate| usize::from(candidate.range.start()));
    assert_eq!(start, text.find("unsafe"));
}

#[test]
fn box_aliases_do_not_shadow_standard_box_evidence() {
    let source = SourceFile::parse(
        "use std::ptr::NonNull; fn f() { let one = Box::new(1); let _ = unsafe { NonNull::new_unchecked(Box::into_raw(one)) }; { use Box as Box2; let one = Box::new(1); let _ = unsafe { NonNull::new_unchecked(Box2::into_raw(one)) }; } { type Box2<T> = Box<T>; let one = Box::new(1); let _ = unsafe { NonNull::new_unchecked(Box2::into_raw(one)) }; } }",
        Edition::CURRENT,
    );
    assert_eq!(
        source
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| check(&node))
            .count(),
        3
    );

    let shadowed = SourceFile::parse(
        "use std::ptr::NonNull; struct Box; impl Box { fn into_raw() {} } fn f() { let _ = unsafe { NonNull::new_unchecked(Box::into_raw()) }; }",
        Edition::CURRENT,
    );
    assert_eq!(
        shadowed
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| check(&node))
            .count(),
        0
    );
}
