use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn only_accepts_references_that_can_use_shorthand() {
    let source = "impl Widget { fn found(self: &'a mut Self) {} fn retained(mut self: &mut Self) {} fn wrapper(self: Box<Self>) {} }";
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let ranges: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .filter_map(|candidate| source.get(std::ops::Range::from(candidate.range)))
        .collect();
    assert_eq!(ranges, ["self: &'a mut Self"]);
}
