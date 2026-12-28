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
fn accepts_direct_option_branch_and_rejects_other_shapes() {
    assert!(lowered(
        "fn f(x: Option<i32>) { match x { Some(_) => Some(1), None => None } }"
    ));
    assert!(!lowered(
        "fn f(x: Option<i32>) { match x { Some(v) => Some(v), None => None, _ => None } }"
    ));
    assert!(!lowered(
        "enum Maybe<T> { Some(T), None } fn f(x: Maybe<i32>) { match x { Maybe::Some(v) => Some(v), Maybe::None => None } }"
    ));
    assert!(!lowered(
        "fn f(x: Option<Option<i32>>) -> Option<i32> { match x { Some(v) => Some(v?), None => None } }"
    ));
    assert!(!lowered(
        "fn f(x: Option<i32>, y: i32) { match x { Some(v) => Some((v, y)), None => None } }"
    ));
}
