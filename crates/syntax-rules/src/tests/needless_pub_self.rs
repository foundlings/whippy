use crate::restricted_visibility::RestrictedVisibility;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_the_written_visibility() {
    let file = SourceFile::parse(
        "pub(in /* current */ self) fn hide() {} pub(self) struct Hidden(pub(self) u8); impl Hidden { pub(self) fn method() {} } pub(super) mod parent {} pub fn open() {}",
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
    assert_eq!(spans, ["pub(in /* current */ self)", "pub(self)"]);
}
