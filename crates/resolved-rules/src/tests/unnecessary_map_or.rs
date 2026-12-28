use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn lowers_positive_shape_and_rejects_negative_shape() {
    let positive = SourceFile::parse(
        "fn f() { value.map_or(false, |x| x == 4); }",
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
    let negative = SourceFile::parse(
        "fn f() { value.map_or(true, |x| x == 4); }",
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
    let macro_receiver = SourceFile::parse(
        "macro_rules! candidate { () => { Some(1) }; } fn f() { candidate!().map_or(false, |x| x == 1); }",
        Edition::Edition2024,
    );
    let macro_count = macro_receiver
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::lower(&call))
        .count();
    assert_eq!(macro_count, 0);
}
