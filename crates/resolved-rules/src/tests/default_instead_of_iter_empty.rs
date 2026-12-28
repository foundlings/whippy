use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn recognizes_only_empty_default_call_shapes() {
    let parsed = SourceFile::parse(
        "fn f() { let _ = std::iter::Empty::<u8>::default(); let _ = std::iter::Empty::<u8>::default(); let _ = Vec::<u8>::default(); }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect();
    assert_eq!(sites.len(), 2);
}
