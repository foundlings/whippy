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

#[test]
fn comparison_edits_only_discard_inert_statements() {
    let parsed = SourceFile::parse(
        "fn f() {
            v.map_or(false, |x| { let _ = 0; x == 4 });
            v.map_or(false, |x| { let _ = record(); x == 4 });
            v.map_or(false, |x| { let x = 1; x == 4 });
            v.map_or(false, |x| { log(); x == 4 });
        }",
        Edition::CURRENT,
    );
    let shapes: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter(|call| call.name_ref().is_some_and(|name| name.text() == "map_or"))
        .map(|call| super::lower(&call).is_some())
        .collect();
    assert_eq!(shapes, [true, false, false, false]);
}
