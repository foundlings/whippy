use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn preserves_enough_hashes_for_the_longest_embedded_terminator() {
    let tree = SourceFile::parse(
        r#####"fn f() { let _ = (r#""quoted""#, br##"a "# and "b"##, cr###"a "# and "b"###, r#"a#b"#); }"#####,
        Edition::Edition2024,
    )
    .tree();
    let spellings = tree
        .syntax()
        .descendants()
        .filter_map(|node| crate::literal_spelling::token(&node))
        .filter_map(|token| super::check(&token))
        .map(|hashes| {
            (
                tree.syntax().text().slice(hashes.range).to_string(),
                hashes.spelling,
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        spellings,
        [
            (
                r####"cr###"a "# and "b"###"####.to_owned(),
                super::Spelling::NeedsRaw
            ),
            (r##"r#"a#b"#"##.to_owned(), super::Spelling::CanCook),
        ]
    );
}
