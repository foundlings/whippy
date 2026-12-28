use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn requires_cooking_without_adding_escapes() {
    let tree = SourceFile::parse(
        r##"fn f() { let _ = (r"", br#"bytes"#, cr"native", r#""quotes""#, r"\path", "plain"); }"##,
        Edition::Edition2024,
    )
    .tree();
    let spellings = tree
        .syntax()
        .descendants()
        .filter_map(|node| crate::literal_spelling::token(&node))
        .filter_map(|token| super::check(&token))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect::<Vec<_>>();
    assert_eq!(spellings, [r#"r"""#, r##"br#"bytes"#"##, r#"cr"native""#]);
}
