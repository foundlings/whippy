use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn lowers_only_written_for_loops() {
    let parsed = SourceFile::parse(
        "fn f(value: Option<u8>, values: Vec<u8>) { for item in value {} for item in values {} }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    assert_eq!(
        parsed
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| super::Site::lower(&node))
            .count(),
        2
    );
}
