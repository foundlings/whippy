use crate::useless_conversion::Conversion;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn recognizes_standard_fallible_call_shapes() {
    let source = SourceFile::parse(
        "fn check(value: String) { let _ = String::try_from(value.clone()); let _: String = value.try_into().unwrap(); let _ = TryFrom::try_from(value); }",
        Edition::Edition2024,
    )
    .tree();
    let calls = source
        .syntax()
        .descendants()
        .filter_map(ast::Expr::cast)
        .filter_map(|expression| Conversion::lower(expression.syntax()))
        .count();
    assert_eq!(calls, 3);
}

#[test]
fn leaves_custom_method_resolution_to_worker() {
    let source = SourceFile::parse(
        "struct Token; impl Token { fn try_from(_: String) -> Self { Self } } fn check(value: String) { let _ = Token::try_from(value); }",
        Edition::Edition2024,
    )
    .tree();
    let calls = source
        .syntax()
        .descendants()
        .filter_map(ast::Expr::cast)
        .filter_map(|expression| Conversion::lower(expression.syntax()))
        .count();
    assert_eq!(calls, 1);
}
