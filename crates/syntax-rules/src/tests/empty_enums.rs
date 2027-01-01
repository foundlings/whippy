use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn identifies_written_empty_enums_and_rejects_conditional_and_nonempty_items() {
    let file = SourceFile::parse(
        "enum Empty {} #[cfg(any())] enum Disabled {} enum Nonempty { A } #[cfg(any())] enum Conditional {} #[cfg_attr(any(), cfg(any()))] enum ConditionalAttribute {} enum VariantConditional { #[cfg(any())] A } mod inner { enum Nested {} }",
        Edition::Edition2024,
    );
    let tree = file.tree();
    let findings: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|finding| tree.syntax().text().slice(finding.range).to_string())
        .collect();
    assert_eq!(findings, ["enum Empty {}", "enum Nested {}"]);
}
