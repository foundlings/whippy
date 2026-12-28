use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_direct_public_items_and_default_exemptions() {
    let file = SourceFile::parse(
        "pub mod paper { pub struct PaperSheet; pub fn from_paper() {} pub fn paper() {} struct PaperPrivate; pub fn sheet_paper() {} }",
        Edition::Edition2024,
    );
    let tree = file.tree();
    let names: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|result| tree.syntax().text().slice(result.range).to_string())
        .collect();
    assert_eq!(names, ["PaperSheet", "sheet_paper"]);
}
