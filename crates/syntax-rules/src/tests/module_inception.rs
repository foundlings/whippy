use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn requires_same_name_and_direct_module_parent() {
    let file = SourceFile::parse(
        concat!(
            "mod alpha { #[doc(hidden)] pub mod r#alpha {} mod beta { mod alpha {} } }",
            "mod nest { fn scoped() { mod nest {} } }",
            "mod gamma { mod gamma; }",
        ),
        Edition::Edition2024,
    );
    assert!(file.errors().is_empty());
    let tree = file.tree();
    let spans: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(spans, ["pub mod r#alpha {}", "mod gamma;"]);
}
