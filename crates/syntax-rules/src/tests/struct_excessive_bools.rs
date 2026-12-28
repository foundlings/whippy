use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn counts_written_boolean_fields_of_named_and_tuple_structs() {
    let parsed = SourceFile::parse(
        "struct Named { a: bool, b: bool, c: core::primitive::bool, d: bool }
         struct Twin(bool, bool, bool, ::std::primitive::bool);
         struct Mixed(bool, bool, bool, Vec<bool>);
         #[repr(C)] struct Foreign(bool, bool, bool, bool);",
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
            "struct Named { a: bool, b: bool, c: core::primitive::bool, d: bool }",
            "struct Twin(bool, bool, bool, ::std::primitive::bool);",
        ]
    );
}
