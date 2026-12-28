use ra_ap_syntax::AstNode as _;
use super::check;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn needs_unsigned_nonzero_guard_before_division() {
    let source = SourceFile::parse(
        "fn f(x: u32, y: u32) { if y != 0 { let _ = x / y; } if y != 0 { let _ = x / x; } }",
        Edition::Edition2024,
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
