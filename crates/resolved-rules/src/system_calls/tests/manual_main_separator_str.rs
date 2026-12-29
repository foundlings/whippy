#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn selects_reference_to_platform_separator_string_conversion() {
    let source = r#"fn f() { let _: &str = &std::path::MAIN_SEPARATOR.to_string(); }"#;
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::super::manual_main_separator_str::lower(&node, &|_| true))
        .collect();
    assert_eq!(sites.len(), 1);
}
