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
fn requires_the_direct_default_literal() {
    assert!(lowered(
        "fn f(x: Option<i32>) -> i32 { match x { Some(v) => v, None => 0 } }"
    ));
    assert!(!lowered(
        "fn f(x: Option<i32>) -> i32 { match x { Some(v) => v, None => 1 } }"
    ));
    assert!(!lowered(
        "fn f(x: Option<i32>) -> i32 { match x { Some(v) => v + 1, None => 0 } }"
    ));
    assert!(lowered(
        "fn f(x: Option<Vec<i32>>) -> Vec<i32> { match x { Some(v) => v, None => Vec::default() } }"
    ));
}
