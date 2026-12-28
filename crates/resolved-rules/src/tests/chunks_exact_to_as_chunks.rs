use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn recognizes_exact_chunk_methods_on_written_slice_parameters() {
    let parsed = SourceFile::parse(
        "fn f(slice: &[u8], other: Vec<u8>) { let _ = slice.chunks_exact(2); let _ = other.chunks_exact(2); let n = 2; let _ = slice.chunks_exact(n); } fn g(slice: &mut [u8]) { let _ = slice.chunks_exact_mut(2); }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect();
    assert_eq!(sites.len(), 4);
}
