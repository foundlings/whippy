use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_only_last_with_some_character() {
    let source = SourceFile::parse(
        "fn f(s: &str) { let _ = s.chars().last() == Some('a'); let _ = Some('b') != s.chars().next_back(); let _ = s.chars().next() == Some('a'); }",
        Edition::Edition2024,
    );
    let nodes = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node))
        .count();
    assert_eq!(nodes, 2);
}
