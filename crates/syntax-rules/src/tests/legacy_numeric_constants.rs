use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_only_known_standard_numeric_modules() {
    let tree = SourceFile::parse(
        "fn f() { let _ = std::f64::NAN; let _ = std::u32::MAX; let _ = custom::f64::NAN; let _ = std::f64::consts::PI; }",
        Edition::Edition2024,
    )
    .tree();
    let reports: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect();
    assert_eq!(reports.len(), 2);
}
