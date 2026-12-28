use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_only_next_with_some_character() {
    let source = SourceFile::parse(
        "fn f(s: &str) { let _ = s.chars().next() == Some('a'); let _ = Some('b') != s.chars().next(); let _ = s.chars().next().unwrap() != 'c'; let _ = s.chars().next_back() == Some('d'); let _ = s.chars().next() == None; }",
        Edition::Edition2024,
    );
    let nodes = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node))
        .count();
    assert_eq!(nodes, 3);
}
