use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn accepts_connected_integer_alternatives_without_crossing_gaps() {
    let source = SourceFile::parse(
        "fn f(n: i32) { match n {
         -1 | -3 | -2 => (), 0 | 1 => (), (3..5) | 6 => (),
         8 | 9..=10 => (), 15..20 | 17..=21 | 22 => (),
         23..=25 | 27 => (), _ => () } }",
        Edition::Edition2024,
    );
    let file = source.tree();
    let spans: Vec<_> = file
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|site| file.syntax().text().slice(site.range).to_string())
        .collect();
    assert_eq!(
        spans,
        ["-1 | -3 | -2", "8 | 9..=10", "15..20 | 17..=21 | 22"]
    );
}
