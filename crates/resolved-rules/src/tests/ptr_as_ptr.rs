use ra_ap_syntax::{AstNode, Edition, SourceFile, TextRange, TextSize};

#[test]
fn grouped_primary_span_keeps_the_narrow_semantic_query() -> Result<(), &'static str> {
    let text = "fn scan(p: *const u32) { let _ = ((p as *const i16)).is_null(); }";
    let file = SourceFile::parse(text, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let site = file
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| super::lower(&node))
        .ok_or("missing written cast")?;
    let report: std::ops::Range<usize> = site.range.into();
    let query = site.question().span;
    assert_eq!(text.get(report), Some("((p as *const i16))"));
    let query_range = TextRange::new(TextSize::new(query.start), TextSize::new(query.end));
    assert_eq!(
        text.get(std::ops::Range::<usize>::from(query_range)),
        Some("p as *const i16")
    );
    Ok(())
}
