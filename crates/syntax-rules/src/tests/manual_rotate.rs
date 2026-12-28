use ra_ap_syntax::AstNode as _;
use super::check;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn needs_same_operand_and_complementary_width() {
    let source = SourceFile::parse(
        "fn f(x: u32, y: u32) { let _ = (x << 7) | (x >> (32 - 7)); let _ = (x << 7) | (y >> (32 - 7)); }",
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
