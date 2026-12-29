use ra_ap_syntax::AstNode as _;
use super::check;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn limits_written_negated_ordering_to_float_parameters() {
    let source = SourceFile::parse(
        "fn f(x: f64, y: f64, n: u32) { let _ = !(x < y); let _ = !(n < 1); }",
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
