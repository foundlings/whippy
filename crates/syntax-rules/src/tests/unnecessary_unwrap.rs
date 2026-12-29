use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn lowered(source: &str) -> bool {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .any(|node| Site::lower(&node).is_some())
}

#[test]
fn requires_the_same_receiver_and_a_success_branch() {
    assert!(lowered(
        "fn f(x: Option<i32>) { if x.is_some() { x.unwrap(); } }"
    ));
    assert!(lowered(
        "fn f(x: Result<i32, ()>) { if x.is_err() { x.unwrap_err(); } }"
    ));
    assert!(!lowered(
        "fn f(x: Option<i32>, y: Option<i32>) { if x.is_some() { y.unwrap(); } }"
    ));
    assert!(!lowered(
        "fn f(x: Option<i32>) { if x.is_some() { x.expect(\"value\"); } }"
    ));
}
