use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};
#[test]
fn detects_written_condition_blocks_including_match_scrutinees() {
    let tree = SourceFile::parse(
        "fn f(x: bool) { if { let y = x; y } {} if { x } {} match { let y = x; y } { _ => () } }",
        Edition::Edition2024,
    )
    .tree();
    let found = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .count();
    assert_eq!(found, 3);
}
