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
    assert_eq!(count("fn f() { (1, 2).0 = 3; }"), 1);
    assert_eq!(count("fn f() { [1, 2][0] = 3; }"), 0);
}

#[test]
fn nested_indices_require_a_direct_array_field() {
    assert_eq!(
        count("fn f(i: usize) { Pair { a: [[0; 2]; 2] }.a[0][i] = 1; }"),
        1
    );
    assert_eq!(
        count("fn f(xs: &mut [i32]) { Wrapper { xs }.field = 1; }"),
        0
    );
}
