use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn requires_nonzero_one_and_pointer_target() {
    let source = SourceFile::parse(
        "fn f() { let _ = 1 as *const u8; let _ = 0 as *const u8; let _ = 1 as u8; let _ = 8 as *const u8; }",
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
