use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn distinguishes_exported_declarations_and_used_markers() {
    let parsed = SourceFile::parse(
        "pub struct Shape { pub sides: u8, marker: () }
         pub struct Tuple(pub u8, ());
         mod private { pub struct Hidden(pub u8, ()); }
         pub enum Kind { Regular, #[doc(hidden)] Spare }
         pub enum Used { Visible, #[doc(hidden)] Active }
         fn use_marker() { let _ = Used::Active; }",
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
    assert_eq!(
        found,
        [
            "pub struct Shape { pub sides: u8, marker: () }",
            "pub struct Tuple(pub u8, ());",
            "pub enum Kind { Regular, #[doc(hidden)] Spare }",
        ]
    );
}
