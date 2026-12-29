use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_conditional_pattern_break() {
    let parsed = SourceFile::parse(
        "fn f(value: Option<u8>) { loop { if let Some(item) = value { let _ = item; } else { break; } } }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let found: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect();
    assert_eq!(found.len(), 1);
}
