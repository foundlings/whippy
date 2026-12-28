use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_only_public_safe_direct_pointer_dereferences() {
    let source = SourceFile::parse(
        "pub fn exposed(pointer: *const u8) { unsafe { let _ = *pointer; let _ = pointer.as_ref(); std::ptr::read(pointer); } }\
         fn private(pointer: *const u8) { unsafe { let _ = *pointer; } }\
         pub unsafe fn marked(pointer: *const u8) { let _ = *pointer; }\
         pub fn unused(pointer: *const u8) { let _ = pointer; }",
        Edition::CURRENT,
    );
    assert_eq!(
        source
            .tree()
            .syntax()
            .descendants()
            .flat_map(|node| check(&node))
            .count(),
        3
    );
}
