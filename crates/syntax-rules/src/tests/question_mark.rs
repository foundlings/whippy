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
fn requires_a_standard_option_failure_return() {
    assert!(lowered(
        "fn f(x: Option<i32>) -> Option<i32> { let Some(v) = x else { return None; }; Some(v) }"
    ));
    assert!(lowered(
        "fn f(x: Option<i32>) -> Option<i32> { if x.is_none() { return None; } x }"
    ));
    assert!(!lowered(
        "fn f(x: Option<i32>) -> Option<i32> { let Some(v) = x else { panic!(); }; Some(v) }"
    ));
}
