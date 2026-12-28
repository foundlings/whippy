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
fn only_literal_fallbacks_can_move_into_unwrap_or() {
    assert!(lowered(
        "fn f(x: Option<i32>) -> i32 { match x { Some(v) => v, None => 7 } }"
    ));
    assert!(!lowered(
        "fn f(x: Option<i32>) -> i32 { match x { Some(v) => v, None => make_value() } }"
    ));
    assert!(!lowered(
        "fn f(x: Option<i32>) -> i32 { match x { Some(v) => v + 1, None => 7 } }"
    ));
}
