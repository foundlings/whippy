use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn count(source: &str) -> usize {
    let nodes = SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants();
    let mut candidates = Vec::new();
    for node in nodes {
        check(&node, &mut candidates);
    }
    candidates.len()
}

#[test]
fn requires_the_assignment_shape() {
    assert_eq!(count("fn f(mut x: (), mut y: ()) { x = { (y = ()) }; }"), 1);
    assert_eq!(count("fn f(mut x: (), mut y: ()) { x = { y = (); }; }"), 0);
}
