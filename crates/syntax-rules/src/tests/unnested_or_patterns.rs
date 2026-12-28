use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn lowers(source: &str) -> bool {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .any(|node| super::check(&node).is_some())
}

#[test]
fn distinguishes_supported_shapes() {
    assert!(lowers(
        "fn sample() { match input { A(1, true) | A(2, true) => (), _ => () } }"
    ));
    assert!(!lowers(
        "fn sample() { match input { A(1, true) | A(2, false) => (), _ => () } }"
    ));
}
