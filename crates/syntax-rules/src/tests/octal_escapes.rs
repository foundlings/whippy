use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn separates_escaped_backslashes_and_leaves_non_octal_digits_alone() {
    let tree = SourceFile::parse(
        r##"fn f() { let _ = ["é\072\06\08\\073", r"\072"]; let _ = b"\0759"; }"##,
        Edition::Edition2024,
    )
    .tree();
    let mut candidates = Vec::new();
    for token in tree
        .syntax()
        .descendants()
        .filter_map(|node| crate::literal_spelling::token(&node))
    {
        super::check(&token, &mut candidates);
    }
    let spellings = candidates
        .iter()
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect::<Vec<_>>();
    assert_eq!(spellings, [r"\072", r"\06", r"\075"]);
}
