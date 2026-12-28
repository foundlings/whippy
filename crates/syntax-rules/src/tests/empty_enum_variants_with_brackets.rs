use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn distinguishes_public_and_bare_tuple_constructors() {
    let file = SourceFile::parse(
        "enum A { Unit, Bare(), Call(), Record {}, Comment{/*text*/} } pub enum B { Tuple(), Brace {} }",
        Edition::Edition2024,
    );
    let tree = file.tree();
    let ranges: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node, |name| name == "Bare"))
        .map(|result| tree.syntax().text().slice(result.range).to_string())
        .collect();
    assert_eq!(ranges, ["()", " {}", " {}"]);
}
