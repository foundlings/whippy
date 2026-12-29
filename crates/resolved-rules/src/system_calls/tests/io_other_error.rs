#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn selects_other_error_constructor() {
    let source = r#"fn f() { let _ = std::io::Error::new(std::io::ErrorKind::Other, "x"); }"#;
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::super::io_other_error::lower(&node, &|_| true))
        .collect();
    assert_eq!(sites.len(), 1);
}
