use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn lowers_written_nan_comparison_operators_and_orders() {
    let source = SourceFile::parse(
        "fn f(a: f32, b: f32, c: f64, d: f64) { a == f32::NAN; f64::NAN != d; a < f32::NAN; f32::NAN <= b; c > f64::NAN; f64::NAN >= d; &(a) == &(f32::NAN); (&f64::NAN) != (&d); }",
        Edition::Edition2024,
    );
    assert!(source.errors().is_empty());
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Comparison::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 8);
}
