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

#[test]
fn commuted_usize_local_offsets_match_only_for_the_same_place() {
    assert_eq!(
        count("fn f(mut x: [i32; 32], i: usize) { x[i + 10] = x[10 + i]; }"),
        1
    );
    assert_eq!(
        count("fn f(mut x: [i32; 32], i: usize) { x[i + 10] = x[11 + i]; }"),
        0
    );
    assert_eq!(
        count("fn f(mut x: [i32; 32], i: usize) { x[i - 10] = x[10 - i]; }"),
        0
    );
    assert_eq!(
        count("fn f(mut x: [i32; 32], i: usize, j: usize) { x[i + 10] = x[10 + j]; }"),
        0
    );
    assert_eq!(
        count("fn f(mut x: [i32; 32], i: i32) { x[i + 10] = x[10 + i]; }"),
        0
    );
    assert_eq!(
        count("fn f(mut x: [i32; 32], next: fn() -> usize) { x[next() + 10] = x[10 + next()]; }"),
        0
    );
    assert_eq!(
        count("fn f(mut x: [i32; 32], i: usize) { x[10 + i] = x[i + 10]; }"),
        1
    );
}
