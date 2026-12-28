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
fn requires_ok_and_err_constructors() {
    assert!(lowered(
        "fn f(x: Option<i32>) -> Result<i32, &'static str> { x.map_or(Err(\"missing\"), Ok) }"
    ));
    assert!(!lowered(
        "fn f(x: Option<i32>) -> Result<i32, &'static str> { x.map_or(Err(\"missing\"), |v| Ok(v + 1)) }"
    ));
    assert!(!lowered(
        "fn f(x: Option<i32>) -> Result<i32, &'static str> { x.map_or(0, Ok) }"
    ));
}
