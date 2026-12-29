use ra_ap_syntax::AstNode as _;
use super::Site;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn needs_both_infinities_and_same_float() {
    let source = SourceFile::parse(
        "fn f(x: f32, y: f32) { let _ = x == f32::INFINITY || x == f32::NEG_INFINITY; let _ = x == f32::INFINITY || y == f32::NEG_INFINITY; }",
        Edition::Edition2024,
    );
    assert_eq!(
        source
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| Site::lower(&node))
            .count(),
        1
    );
}
