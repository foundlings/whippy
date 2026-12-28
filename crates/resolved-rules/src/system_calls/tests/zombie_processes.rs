#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn finds_unwaited_child_and_ignores_waited_child() {
    let source = r#"fn f() { let _child = std::process::Command::new("x").spawn().unwrap(); let mut child = std::process::Command::new("x").spawn().unwrap(); child.wait(); }"#;
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::super::zombie_processes::lower(&node))
        .collect();
    assert_eq!(sites.len(), 1);
}
