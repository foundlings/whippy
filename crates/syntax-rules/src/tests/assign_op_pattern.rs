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
    assert_eq!(count("fn f(mut x: i32) { x = 3 + x; }"), 1);
    assert_eq!(count("fn f(mut x: i32) { x = x * 2 + x; x = 2 - x; }"), 0);
}

#[test]
fn known_array_and_reference_operands_have_primitive_evidence() {
    assert_eq!(count("fn f(a: &mut [i32; 3]) { a[0] = a[0] + a[1]; }"), 1);
    assert_eq!(count("fn f(a: &mut i32) { *a = *a + 1; }"), 1);
    assert_eq!(count("fn f(a: &mut [Other; 3]) { a[0] = a[0] + a[1]; }"), 0);
}
