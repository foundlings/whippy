use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn finds_whole_float_literals_and_preserves_the_literal() {
    let tree = SourceFile::parse(
        "fn f() { let _ = 2f32.ceil(); let _ = 1_2.0_0f64.floor(); let _ = 4e2_f32.round(); }",
        Edition::Edition2024,
    )
    .tree();
    let findings: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::check(&call))
        .map(|(candidate, replacement)| {
            (
                tree.syntax().text().slice(candidate.range).to_string(),
                candidate.message,
                replacement,
            )
        })
        .collect();
    assert_eq!(
        findings,
        [
            (
                "2f32.ceil()".to_owned(),
                "used the `ceil` method with a whole number float",
                "2f32".to_owned()
            ),
            (
                "1_2.0_0f64.floor()".to_owned(),
                "used the `floor` method with a whole number float",
                "1_2.0_0f64".to_owned()
            ),
            (
                "4e2_f32.round()".to_owned(),
                "used the `round` method with a whole number float",
                "4e2_f32".to_owned()
            ),
        ]
    );
}

#[test]
fn rejects_fractional_and_non_rounding_calls() {
    let tree = SourceFile::parse(
        "fn f() { let _ = 0.125f64.round(); let _ = 2.ceil(); let _ = 2e-3f64.floor(); let _ = 4f32.trunc(); let n = 2f32; let _ = n.ceil(); }",
        Edition::Edition2024,
    )
    .tree();
    assert!(
        tree.syntax()
            .descendants()
            .filter_map(ast::MethodCallExpr::cast)
            .filter_map(|call| super::check(&call))
            .next()
            .is_none()
    );
}
