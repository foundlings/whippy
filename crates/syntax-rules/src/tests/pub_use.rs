use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn anchors_public_reexports_at_pub() {
    let file = SourceFile::parse(
        "#[doc(hidden)] pub use crate::{item as renamed, sibling::*}; pub(crate) use crate::item; use crate::sibling;",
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
    assert_eq!(spans, ["pub use crate::{item as renamed, sibling::*};"]);
}
