use ra_ap_syntax::{AstNode, Edition, SourceFile, TextRange, TextSize};

#[test]
fn requests_only_direct_mutable_pointer_casts_from_as_ptr() -> Result<(), &'static str> {
    let text = "fn scan(bytes: &[u8], pointer: *const u8) { let _ = bytes.as_ptr() as *mut u8; let _ = bytes.as_ptr() as *mut _; let _ = bytes.as_ptr() as *const u8; let _ = pointer as *mut u8; let _ = bytes.as_mut_ptr() as *mut u8; let _ = { bytes.as_ptr() } as *mut u8; let _ = (bytes.as_ptr()) as *mut u8; }";
    let source = SourceFile::parse(text, Edition::Edition2024);
    assert!(source.errors().is_empty());
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 3);
    let query = sites
        .first()
        .ok_or("missing explicit target")?
        .question()
        .span;
    let range = TextRange::new(TextSize::new(query.start), TextSize::new(query.end));
    let range: std::ops::Range<usize> = range.into();
    assert_eq!(text.get(range), Some("bytes.as_ptr() as *mut u8"));
    Ok(())
}
