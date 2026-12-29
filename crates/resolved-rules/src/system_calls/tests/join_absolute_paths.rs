#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn selects_separator_prefixed_join_argument() {
    let source = r#"fn f(path: &std::path::Path) { let _ = path.join("/root"); let _ = path.join("root"); }"#;
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::super::join_absolute_paths::lower(&node))
        .collect();
    assert_eq!(sites.len(), 1);
}
