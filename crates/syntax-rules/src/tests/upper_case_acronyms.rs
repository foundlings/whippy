use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_private_type_names_and_variants() {
    let file = SourceFile::parse(
        "struct CSS; struct Http; enum Demo { XML, IO } pub enum Public { CSS }",
        Edition::Edition2024,
    );
    let tree = file.tree();
    let mut findings = Vec::new();
    for node in tree.syntax().descendants() {
        super::check(&node, &mut findings);
    }
    let names: Vec<_> = findings
        .iter()
        .map(|result| tree.syntax().text().slice(result.range).to_string())
        .collect();
    assert_eq!(names, ["CSS", "XML"]);
}
