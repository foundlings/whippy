use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn lowers(source: &str) -> bool {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .any(|node| super::BooleanBranches::lower(&node).is_some())
}

#[test]
fn distinguishes_supported_shapes() {
    assert!(lowers(
        "fn sample() { match input { 1 if guard => true, _ => false } }"
    ));
    assert!(!lowers(
        "fn sample() { match input { 1 if guard => true, 2 => true, _ => false } }"
    ));
}
