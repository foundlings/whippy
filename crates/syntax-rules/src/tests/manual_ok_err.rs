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
fn recognizes_direct_owned_projections() {
    assert!(lowered(
        "fn f(x: Result<i32, ()>) -> Option<i32> { match x { Ok(v) => Some(v), Err(_) => None } }"
    ));
    assert!(lowered(
        "fn f(x: Result<i32, ()>) -> Option<()> { match x { Err(v) => Some(v), Ok(_) => None } }"
    ));
    assert!(lowered(
        "fn f(x: Result<i32, ()>) -> Option<i32> { match x { Ok(v) => Some(v), _v => None } }"
    ));
    assert!(lowered(
        "fn f(x: Result<i32, ()>) -> Option<i32> { match x { Ok(v) => Some(v), _v @ _ => None } }"
    ));
    assert!(lowered(
        "fn f(x: Result<i32, ()>) -> Option<i32> { if let Ok(v) = x { Some(v) } else { None } }"
    ));
    assert!(lowered(
        "fn f(x: Result<i32, ()>) -> Option<()> { if let Err(v) = x { Some(v) } else { None } }"
    ));
    assert!(lowered(
        "fn f(x: Result<i32, ()>) -> Option<i32> { if false { None } else if let Ok(v) = x { Some(v) } else { None } }"
    ));
}

#[test]
fn rejects_guards_lookalikes_and_transformed_payloads() {
    assert!(!lowered(
        "fn f(x: Result<i32, ()>) -> Option<i32> { match x { Ok(mut v) => Some(v), _ => None } }"
    ));
    assert!(!lowered(
        "fn f(x: Result<i32, ()>) -> Option<i32> { match x { Ok(v) => Some(v + 1), Err(_) => None } }"
    ));
    assert!(!lowered(
        "fn f(x: Result<i32, ()>, other: i32) -> Option<i32> { match x { Ok(v) => Some(other), Err(_) => None } }"
    ));
    assert!(!lowered(
        "fn f(x: Result<i32, ()>) -> Option<i32> { match x { Ok(v) => Some(v), Err(_) => Some(0) } }"
    ));
    assert!(!lowered(
        "fn f(x: Result<i32, ()>) -> Option<i32> { match x { Ok(v) if v > 0 => Some(v), Err(_) => None } }"
    ));
    assert!(!lowered(
        "fn f(x: Result<i32, ()>) -> Option<i32> { match x { Ok(1) => Some(1), Err(_) => None } }"
    ));
    assert!(!lowered(
        "fn f(x: Result<i32, ()>) -> Option<i32> { match x { Ok(v) => Some(v), Err(_) => { work(); None } } }"
    ));
    assert!(!lowered(
        "fn f(x: Result<i32, ()>) -> Option<i32> { match x { Ok(v) => Some(v), Err(_) => None, _ => None } }"
    ));
    assert!(!lowered(
        "fn f(x: Result<i32, ()>) -> Option<i32> { match x { _ => None, Ok(v) => Some(v) } }"
    ));
    assert!(!lowered(
        "fn f(x: Result<i32, ()>) -> Option<i32> { match x { Local::Ok(v) => Some(v), Local::Err(_) => None } }"
    ));
}
