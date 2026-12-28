use crate::restricted_visibility::RestrictedVisibility;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_the_written_visibility() {
    let file = SourceFile::parse(
        "mod m { pub(in crate) struct Shared(pub(in crate) u8); pub(in super) struct Parent; mod n { pub(in crate::m) struct Selected; pub(self) fn local() {} } }",
        Edition::Edition2024,
    );
    assert!(file.errors().is_empty());
    let tree = file.tree();
    let spans: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| RestrictedVisibility::lower(&node))
        .filter_map(|visibility| super::check(&visibility))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(spans, ["pub(in crate)", "pub(in super)"]);
}
