use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::Facts;

#[test]
fn distinguishes_loop_equality_from_singletons_and_other_uses() {
    let source = SourceFile::parse(
        "fn f(n: i32) { for _ in 3..3 {} for _ in 4..=4 {}
         for _ in -1..=-2 {} for _ in 1..2 {}
         let _ = 6..6; let _ = 8..2; let _ = n..2; }",
        Edition::Edition2024,
    );
    let file = source.tree();
    let spans: Vec<_> = file
        .syntax()
        .descendants()
        .filter_map(|node| super::Range::lower(&node))
        .filter_map(|site| site.check(&Facts::default()))
        .map(|site| file.syntax().text().slice(site.range).to_string())
        .collect();
    assert_eq!(spans, ["3..3", "-1..=-2", "8..2"]);
}
