use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn lowers(source: &str) -> bool {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .any(|node| super::Binding::lower(&node).is_some())
}

#[test]
fn distinguishes_supported_shapes() {
    assert!(lowers(
        "fn sample() { let out = if let Some(item) = input { item } else { return; }; }"
    ));
    assert!(!lowers(
        "fn sample() { let out = if let Some(item) = input { other } else { return; }; }"
    ));
}
