use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn matches_written_slice_length_multiplied_by_size() {
    let parsed = SourceFile::parse(
        "use std::mem::size_of; fn f(slice: &[u8], values: Vec<u8>) { let _ = slice.len() * size_of::<u8>(); let _ = size_of::<u8>() * slice.len(); let _ = size_of::<u16>() * slice.len(); let _ = values.len() * size_of::<u8>(); }",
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
