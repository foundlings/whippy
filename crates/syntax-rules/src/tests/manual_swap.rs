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
    assert_eq!(
        count("fn f(mut x: i32, mut y: i32) { x ^= y; y ^= x; x ^= y; }"),
        1
    );
    assert_eq!(
        count("fn f(mut x: i32, mut y: i32) { let save = x; x = y; y = save + 1; }"),
        0
    );
}

#[test]
fn supports_array_indices_but_respects_const_version_overrides() {
    assert_eq!(
        count("fn f(mut x: [i32; 3], i: usize) { let save = x[i]; x[i] = x[i+1]; x[i+1] = save; }"),
        1
    );
    assert_eq!(
        count(
            "#[clippy::msrv = \"1.84\"] const fn f(mut x: i32, mut y: i32) { let save = x; x = y; y = save; }"
        ),
        0
    );
    assert_eq!(
        count(
            "#[clippy::msrv = \"1.85\"] const fn f(mut x: i32, mut y: i32) { let save = x; x = y; y = save; }"
        ),
        1
    );
}
