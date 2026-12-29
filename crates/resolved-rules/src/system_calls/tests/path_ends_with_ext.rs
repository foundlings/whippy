#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn selects_short_extension_suffix() {
    let source = r#"fn f(path: &std::path::Path) { let _ = path.ends_with(".rs"); let _ = path.ends_with(".git"); }"#;
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::super::path_ends_with_ext::lower(&node))
        .collect();
    assert_eq!(sites.len(), 1);
}
