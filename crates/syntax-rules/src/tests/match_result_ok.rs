use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn lowers(source: &str) -> bool {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .any(|node| super::ResultCondition::lower(&node).is_some())
}

#[test]
fn distinguishes_supported_shapes() {
    assert!(lowers("fn sample() { if let Some(item) = input.ok() {} }"));
    assert!(!lowers(
        "fn sample() { if let Some(item) = input.ok(argument) {} }"
    ));
}
