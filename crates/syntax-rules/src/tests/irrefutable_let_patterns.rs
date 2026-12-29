use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn collects_only_let_conditions() {
    let parsed = SourceFile::parse(
        "fn f(value: u8, maybe: Option<u8>) { if let bound = value {} if let Some(_) = maybe {} while let bound = value {} }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let count = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .count();
    assert_eq!(count, 3);
}
