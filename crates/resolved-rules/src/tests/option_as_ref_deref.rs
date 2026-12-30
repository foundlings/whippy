use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn lowers_positive_shape_and_rejects_negative_shape() {
    let positive = SourceFile::parse(
        "fn f() { value.as_ref().map(|x| &**x); }",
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
        "fn f() { value.as_ref().map(|x| x); }",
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
fn projections_preserve_arguments_and_require_supported_rust() {
    let file = SourceFile::parse(
        r#"fn f() {
            a.as_ref().map(String::as_str);
            b.as_mut().map(|word| &mut **word);
            c.as_ref().map(|value| { value.as_str() });
            d.as_ref().map(|value| other.as_str());
            e.as_mut().map(|word| &**word);
            f.as_ref().map(|item| item.len());
        }"#,
        Edition::Edition2024,
    );
    let projections: Vec<_> = file
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::lower(&call))
        .map(|(site, edit)| {
            assert!(!site.available(Some("1.39"), None));
            assert!(site.available(Some("1.40"), None));
            assert!(site.check(&whippy_evidence::Facts::default()).is_none());
            (edit.message, edit.replacement)
        })
        .collect();
    assert_eq!(
        projections,
        [
            (
                "called `.as_ref().map(String::as_str)` on an `Option` value".to_owned(),
                "a.as_deref()".to_owned()
            ),
            (
                "called `.as_mut().map(|word| &mut **word)` on an `Option` value".to_owned(),
                "b.as_deref_mut()".to_owned()
            ),
            (
                "called `.as_ref().map(|value| { value.as_str() })` on an `Option` value"
                    .to_owned(),
                "c.as_deref()".to_owned()
            ),
        ]
    );
}
