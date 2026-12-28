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
    assert_eq!(count("fn f(mut x: i32, mut y: i32) { x = y; y = x; }"), 1);
    assert_eq!(count("fn f(mut x: i32, y: i32) { x = y; x = x; }"), 0);
}

#[test]
fn declarations_cannot_compare_the_shadowed_root_as_the_same_place() {
    assert_eq!(count("fn f(mut x: i32) { let y = x; x = y; }"), 1);
    assert_eq!(
        count("fn f(x: (i32, i32)) { let mut x = x.0; x.0 = x; }"),
        0
    );
}
