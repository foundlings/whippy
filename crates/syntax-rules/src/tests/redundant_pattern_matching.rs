use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn lowers(source: &str) -> bool {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .any(|node| super::Test::lower(&node).is_some())
}

#[test]
fn distinguishes_supported_shapes() {
    assert!(lowers("fn sample() { if let Ok(_) = input {} }"));
    assert!(!lowers("fn sample() { if let Ok(5) = input {} }"));
}
