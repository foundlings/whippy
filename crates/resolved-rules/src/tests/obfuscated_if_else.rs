use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn lowers_positive_shape_and_rejects_negative_shape() {
    let positive = SourceFile::parse(
        "fn f() { true.then_some(1).unwrap_or(0); }",
        Edition::Edition2024,
    );
    let positive_count = positive
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::lower(&call))
        .count();
    assert!(positive_count > 0);
    let negative = SourceFile::parse("fn f() { ready.unwrap_or(0); }", Edition::Edition2024);
    let negative_count = negative
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::lower(&call))
        .count();
    assert_eq!(negative_count, 0);

    let comparison = SourceFile::parse(
        "fn f(value: u8) { (value == 1).then_some(2).unwrap_or(3); }",
        Edition::Edition2024,
    );
    let comparison_count = comparison
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::lower(&call))
        .count();
    assert_eq!(comparison_count, 1);

    let split = SourceFile::parse(
        "fn f(value: bool) { let partial = value.then_some(2); partial.unwrap_or(3); }",
        Edition::Edition2024,
    );
    let split_count = split
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::lower(&call))
        .count();
    assert_eq!(split_count, 0);
}
