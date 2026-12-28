use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn identifies_the_written_codepoints_once_per_literal() {
    let input = format!(
        r#"fn f() {{ let _ = ("a{shy}b{zws}c", r"a{wj}", '{zws}', "a\u{{200b}}", "{joiner}"); }}"#,
        shy = '\u{ad}',
        zws = '\u{200b}',
        wj = '\u{2060}',
        joiner = '\u{200d}',
    );
    let tree = SourceFile::parse(&input, Edition::Edition2024).tree();
    let checks = tree
        .syntax()
        .descendants()
        .filter_map(|node| crate::literal_spelling::token(&node))
        .filter_map(|token| super::check(&token))
        .count();
    assert_eq!(checks, 3);
}
