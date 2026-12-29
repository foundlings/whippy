use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn collects_literal_integer_comparisons_only() {
    let parsed = SourceFile::parse(
        "fn f(value: u8, signed: i8) { let _ = value >= 0; let _ = value < 0; let _ = signed >= 0; let _ = value < 8; }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Comparison::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 3);
}
