use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn suggests_byte_literals_for_short_ascii_conversions_and_preserves_spelling() {
    let tree = SourceFile::parse(
        r##"fn f() {
            let _ = "abc".as_bytes();
            let _ = r#"raw"#.as_bytes();
            let _ = "a\nb".as_bytes();
            let _ = "owned".to_owned().into_bytes();
            let _ = "string".to_string().into_bytes();
            let _ = "12345678901234567890123456789012".as_bytes();
        }"##,
        Edition::Edition2024,
    )
    .tree();
    let replacements = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|(_, replacement)| replacement)
        .collect::<Vec<_>>();
    assert_eq!(
        replacements,
        [
            "b\"abc\"",
            "br#\"raw\"#",
            "b\"a\\nb\"",
            "b\"owned\".to_vec()",
            "b\"string\".to_vec()",
            "b\"12345678901234567890123456789012\"",
        ]
    );
}

#[test]
fn excludes_long_non_ascii_match_scrutinee_and_macro_inputs() {
    let tree = SourceFile::parse(
        r##"fn f() {
            let _ = "123456789012345678901234567890123".as_bytes();
            let _ = "é".as_bytes();
            match "x".as_bytes() { b"x" => (), _ => () }
            macro_rules! take { ($value:expr) => { $value }; }
            take!("macro".as_bytes());
            let _ = include_str!("asset.txt").as_bytes();
        }"##,
        Edition::Edition2024,
    )
    .tree();
    let count = tree
        .syntax()
        .descendants()
        .filter_map(|node| ast::MethodCallExpr::cast(node.clone()))
        .filter(|call| super::check(call.syntax()).is_some())
        .count();
    assert_eq!(count, 0);
}
