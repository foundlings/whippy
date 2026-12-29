use ra_ap_syntax::AstNode as _;
use super::check;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn only_direct_nan_constant_casts_to_integer() {
    let source = SourceFile::parse(
        "fn f() { let _ = f64::NAN as i32; let _ = 1.0f64 as i32; let _ = f64::NAN as f32; }",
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
