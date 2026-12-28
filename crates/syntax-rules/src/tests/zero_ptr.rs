use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn finds_literal_zero_in_pointer_casts() {
    let text =
        "fn f() { let _ = (0x00_u32) as *const i32; let _ = 0 as u64; let _ = 1 as *mut i32; }";
    let parsed = SourceFile::parse(text, Edition::CURRENT);
    assert_eq!(
        parsed
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| check(&node))
            .count(),
        1
    );
}
