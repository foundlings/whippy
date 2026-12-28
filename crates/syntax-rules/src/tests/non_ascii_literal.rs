use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn distinguishes_literal_unicode_from_escaped_values_and_c_strings() {
    let tree = SourceFile::parse(
        r#"fn f() { let _ = ("ø", r"ø", 'λ', "\u{f8}", '\u{3bb}', c"ø", b"\xf8"); }"#,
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
    assert_eq!(spellings, [r#""ø""#, r#"r"ø""#, "'λ'"]);
}
