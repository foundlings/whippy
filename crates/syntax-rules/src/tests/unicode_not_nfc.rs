use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_written_string_and_character_spellings_only() {
    let source = "fn f() { let _ = (\"ASCII\", \"é\", '\\u{212a}', \
                  '\u{212a}', \"e\u{301}\", r\"a\u{30a}\", c\"e\u{301}\"); }";
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let spellings: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| crate::literal_spelling::token(&node))
        .filter_map(|token| super::check(&token))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(spellings, ["'\u{212a}'", "\"e\u{301}\"", "r\"a\u{30a}\""]);
}
