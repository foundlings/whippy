use ra_ap_syntax::{Edition, SourceFile};
#[test]
fn detects_statement_blocks_and_leaves_expression_blocks_to_unused_braces() {
    let tree = SourceFile::parse("fn f(x: bool) { if { let y = x; y } {} if { x } {} match { let y = x; y } { _ => () } }", Edition::Edition2024).tree();
    let found = tree.syntax().descendants().filter_map(|node| super::check(&node)).count();
    assert_eq!(found, 2);
}
