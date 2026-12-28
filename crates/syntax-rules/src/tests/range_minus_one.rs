use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::Facts;

#[test]
fn requires_an_inclusive_range_with_one_on_the_right() {
    let source = SourceFile::parse(
        "fn f() { for _ in 0..=(9 - 1) {} for _ in 0..9 - 1 {}
         for _ in 0..=1 - 9 {} let _ = 0..=9 - 1; (0..=7 - 1).sum(); }",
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
    assert_eq!(spans, ["0..=(9 - 1)", "0..=7 - 1"]);
}
