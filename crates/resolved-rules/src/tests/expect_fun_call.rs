use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn lowers_positive_shape_and_rejects_negative_shape() {
    let positive = SourceFile::parse("fn f() { value.expect(message()); }", Edition::Edition2024);
    let positive_sites = positive
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::lower(&call))
        .collect::<Vec<_>>();
    assert_eq!(positive_sites.len(), 1);
    assert!(positive_sites.first().is_some_and(|site| {
        Some(usize::from(site.range.start()))
            == "fn f() { value.expect(message()); }".find("expect(")
    }));
    let negative = SourceFile::parse(
        "fn f() { value.expect(\"message\"); }",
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
    let constant = SourceFile::parse(
        "fn f() { const { value.expect(message()); } }",
        Edition::Edition2024,
    );
    let constant_count = constant
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::lower(&call))
        .count();
    assert_eq!(constant_count, 0);
}
