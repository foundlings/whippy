use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::Want;

#[test]
fn lowers_positive_shape_and_rejects_negative_shape() {
    let positive = SourceFile::parse(
        "fn f() { value.map_or_else(|| 0, |x| x); }",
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
        "fn f() { value.map_or_else(|| 0, |x| 4); }",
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


#[test]
fn lowers_local_forwarding_tuple_reconstruction_and_return_shapes() {
    let source = SourceFile::parse(
        r#"
        fn f() {
            let direct = Some(1);
            direct.map_or_else(|| 0, |value| value);
            let temporary = Some(2);
            temporary.map_or_else(|| 0, |value| { let forwarded = value; forwarded });
            let tuple = Some((3, true));
            tuple.map_or_else(|| (0, false), |value| {
                let forwarded = value;
                let (number, flag) = forwarded;
                return (number, flag);
            });
            let destructured = Some((4, false));
            destructured.map_or_else(|| (0, true), |(number, flag)| (number, flag));
        }
        "#,
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(super::lower)
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 4);
}
