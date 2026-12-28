use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::Facts;

#[test]
fn recognizes_only_used_exclusive_ranges_and_both_operand_orders() {
    let source = SourceFile::parse(
        "fn f() { for _ in 0..(9 + 1) {} for _ in 0..1 + 9 {}
         for _ in 0..=9 + 1 {} for _ in 0..9 + 2 {} let _ = 0..9 + 1; }",
        Edition::Edition2024,
    );
    let file = source.tree();
    let spans: Vec<_> = file
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node))
        .filter_map(|site| site.check(&Facts::default()))
        .map(|site| file.syntax().text().slice(site.range).to_string())
        .collect();
    assert_eq!(spans, ["0..(9 + 1)", "0..1 + 9"]);
}
