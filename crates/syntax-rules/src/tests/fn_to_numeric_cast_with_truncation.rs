use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn only_small_targets_truncate_function_items() {
    let source = SourceFile::parse(
        "fn target() {} fn f() { let pointer: fn() = target; let _ = pointer as u8; let _ = target as u32; let _ = target as usize; }\
         fn parameter_shadow(target: u32) { let _ = target as u32; }\
         fn local_shadow() { let target = 1u32; let _ = target as u32; }",
        Edition::CURRENT,
    );
    assert_eq!(
        source
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| check(&node))
            .count(),
        2
    );
}
