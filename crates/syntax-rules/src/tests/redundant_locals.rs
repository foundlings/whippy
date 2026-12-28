use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

fn count(source: &str) -> usize {
    let nodes = SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants();
    nodes
        .filter_map(ast::LetStmt::cast)
        .filter_map(|node| check(&node))
        .count()
}

#[test]
fn requires_the_assignment_shape() {
    assert_eq!(count("fn f(x: i32) { let x = x; }"), 1);
    assert_eq!(
        count("fn f(mut x: i32) { { let mut x = x; x = 2; } let x: i32 = x; }"),
        0
    );
}

#[test]
fn lexical_shadows_and_async_body_boundaries() {
    assert_eq!(count("fn f(x: i32) { if true { let x = x; } }"), 1);
    assert_eq!(
        count("fn f(x: i32) { if let Some(x) = unknown() { let x = x; } }"),
        0
    );
    assert_eq!(
        count("fn f(x: i32) { let _ = async move { let x = x; }; }"),
        0
    );
}
