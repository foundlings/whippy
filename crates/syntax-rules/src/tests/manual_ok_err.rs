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
fn requires_result_variants_and_preserved_success() {
    assert!(lowered(
        "fn f(x: Result<i32, ()>) -> Option<i32> { match x { Ok(v) => Some(v), Err(_) => None } }"
    ));
    assert!(!lowered(
        "fn f(x: Result<i32, ()>) -> Option<i32> { match x { Ok(v) => Some(v + 1), Err(_) => None } }"
    ));
    assert!(!lowered(
        "fn f(x: Result<i32, ()>) -> Option<i32> { match x { Ok(v) => Some(v), Err(_) => Some(0) } }"
    ));
}
