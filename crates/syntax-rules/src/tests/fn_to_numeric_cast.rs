use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_function_items_at_pointer_width_and_larger() {
    let source = SourceFile::parse(
        "fn target() {} fn f(value: u32) { let _ = target as u64; let _ = target as isize; let pointer: fn() = target; let _ = pointer as i64; let _ = target as usize; let _ = value as u64; }\
         fn parameter_shadow(target: u32) { let _ = target as u64; }\
         fn local_shadow() { let target = 1u32; let _ = target as u64; }",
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
}
