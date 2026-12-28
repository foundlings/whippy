use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn finds_inline_test_modules_followed_by_ordinary_items() {
    let parsed = SourceFile::parse(
        "#[cfg(test)] mod imported; mod inner { #[cfg(test)] mod verify {} fn later() {} }
         mod ordered { fn first() {} #[cfg(test)] mod verify {} }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let found: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(found, ["mod verify {}"]);
}
