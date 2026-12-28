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
    assert_eq!(count("fn f(mut x: (i32, i32)) { x.0 = (x.0); }"), 1);
    assert_eq!(
        count("fn f(mut x: [i32; 2], next: fn() -> usize) { x[next()] = x[next()]; }"),
        0
    );
}

#[test]
fn numeric_index_spelling_and_constant_arithmetic_can_match() {
    assert_eq!(count("fn f(mut x: [i32; 8]) { x[0x3] = x[1 + 2]; }"), 1);
}
