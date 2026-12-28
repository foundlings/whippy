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
fn requires_identity_and_both_option_branches() {
    assert!(lowered(
        "fn f(x: Option<i32>) { x.and_then(|v| if v > 0 { Some(v) } else { None }) }"
    ));
    assert!(!lowered(
        "fn f(x: Option<i32>) { x.and_then(|v| if v > 0 { Some(v + 1) } else { None }) }"
    ));
    assert!(!lowered(
        "fn f(x: Option<i32>) { x.and_then(|v| if v > 0 { Some(v) } else { Some(0) }) }"
    ));
}
