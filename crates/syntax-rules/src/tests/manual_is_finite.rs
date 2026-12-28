use ra_ap_syntax::AstNode as _;
use super::Site;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn needs_both_infinities_and_same_float() {
    let source = SourceFile::parse(
        "fn f(x: f64, y: f64) { let _ = x != f64::INFINITY && x != f64::NEG_INFINITY; let _ = x != f64::INFINITY && y != f64::NEG_INFINITY; }",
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
