use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn distinguishes_float_literals_from_runtime_and_signed_operands() {
    let parsed = SourceFile::parse(
        r#"fn check() {
        let _ = ((0e3_f32 / (0f32)));
        let _ = 0.0 / 0.0f64;
        let _ = 0.0 / 1e-99f32;
        let _ = 0.0 / 1e-99f64;
        let _ = -0.0 / 0.0;
        let _ = 0 / 0;
        let _ = 0.0 / other;
    }"#,
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let spans: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(
        spans,
        ["((0e3_f32 / (0f32)))", "0.0 / 0.0f64", "0.0 / 1e-99f32"]
    );
}
