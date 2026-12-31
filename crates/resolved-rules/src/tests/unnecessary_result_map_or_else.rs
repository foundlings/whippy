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

#[test]
fn lowers_shared_forwarding_shapes_for_result_and_keeps_changed_values_quiet() {
    let source = SourceFile::parse(
        r#"
        fn f() {
            let direct: Result<i32, ()> = Ok(1);
            direct.map_or_else(|error| error, |value| value);
            let temporary: Result<i32, ()> = Ok(2);
            temporary.map_or_else(|error| error, |value| {
                let forwarded = value;
                let forwarded_again = forwarded;
                return forwarded_again;
            });
            let tuple: Result<(i32, bool), ()> = Ok((3, true));
            tuple.map_or_else(|error| error, |value| {
                let forwarded = value;
                let (number, flag) = forwarded;
                return (number, flag);
            });
            let destructured: Result<(i32, bool), ()> = Ok((4, false));
            destructured.map_or_else(|error| error, |(number, flag)| (number, flag));
            let changed: Result<i32, ()> = Ok(5);
            changed.map_or_else(|error| error, |value| { let forwarded = value + 1; forwarded });
        }
        "#,
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::lower(&call))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 4);
}
