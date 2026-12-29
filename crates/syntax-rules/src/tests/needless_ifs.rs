use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};
#[test]
fn reports_empty_branches_even_when_the_condition_has_side_effects() {
    let tree = SourceFile::parse(
        "fn f(flag: bool) { if flag {} if call() {} if flag { work(); } if flag {} else {} }",
        Edition::Edition2024,
    )
    .tree();
    let found = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|site| usize::from(site.range.start()))
        .collect::<Vec<_>>();
    let source = tree.syntax().text().to_string();
    assert_eq!(found.len(), 2);
    assert_eq!(found.first().copied(), source.find("if flag {}"));
    assert_eq!(found.last().copied(), source.find("if call() {}"));
}
