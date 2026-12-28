use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn count(source: &str) -> usize {
    let nodes = SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants();
    nodes.filter_map(|node| check(&node)).count()
}

#[test]
fn requires_the_assignment_shape() {
    assert_eq!(count("fn f(mut x: i32) { x += 3 + x; }"), 1);
    assert_eq!(count("fn f(mut x: i32) { x -= 3 - x; x += x - 1; }"), 0);
}
