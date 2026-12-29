#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn selects_flag_like_single_argument() {
    let source = r#"fn f() { std::process::Command::new("x").arg("-x value"); std::process::Command::new("x").arg("ordinary words"); }"#;
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::super::suspicious_command_arg_space::lower(&node))
        .collect();
    assert_eq!(sites.len(), 1);
}
