use ra_ap_syntax::AstNode as _;
use super::check;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn needs_same_integer_parameter_and_negation() {
    let source = SourceFile::parse(
        "fn f(x: u32, y: u32) { let _ = x & x.wrapping_neg(); let _ = x & y.wrapping_neg(); }",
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
