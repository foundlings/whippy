use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn matches_same_collection_zero_to_len_ranges() {
    let parsed = SourceFile::parse(
        "fn f(a: Vec<u8>, b: Vec<u8>) { let _ = a.iter().zip(0..a.len()); let _ = a.iter().zip(0..b.len()); let _ = a.iter().zip(1..a.len()); }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect();
    assert_eq!(sites.len(), 1);
}
