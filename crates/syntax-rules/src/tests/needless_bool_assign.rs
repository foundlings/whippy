use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};
#[test]
fn requires_opposite_literal_assignments_to_one_local() {
    let tree = SourceFile::parse("fn f(c: bool) { let mut b = false; if c { b = true; } else { b = false; } if c { b = true; } else { b = true; } }", Edition::Edition2021).tree();
    let found = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .count();
    assert_eq!(found, 1);
}
