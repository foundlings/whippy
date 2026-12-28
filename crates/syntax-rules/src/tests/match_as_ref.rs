use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn lowers(source: &str) -> bool {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .any(|node| super::BorrowMatch::lower(&node).is_some())
}

#[test]
fn distinguishes_supported_shapes() {
    assert!(lowers(
        "fn sample() { match input { Some(ref item) => Some(item), None => None } }"
    ));
    assert!(!lowers(
        "fn sample() { match input { Some(ref item) => Some(other), None => None } }"
    ));
}
