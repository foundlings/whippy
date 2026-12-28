use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::Want;

#[test]
fn lowers_positive_shape_and_rejects_negative_shape() {
    let positive = SourceFile::parse(
        "fn f() { value.map_or_else(|e| e, |x| x); }",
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
    let asks_for_unadjusted_body = positive
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::lower(&call))
        .flat_map(|site| site.questions().collect::<Vec<_>>())
        .any(|ask| ask.want == Want::UnadjustedExpression);
    assert!(asks_for_unadjusted_body);
    let negative = SourceFile::parse(
        "fn f() { value.map_or_else(|e| 0, |x| x + 1); }",
        Edition::Edition2024,
    );
    let negative_count = negative
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::lower(&call))
        .count();
    assert_eq!(negative_count, 0);
}
