#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn selects_direct_numeric_parse_after_read_line() {
    let source = r#"fn f() { let mut line = String::new(); std::io::stdin().read_line(&mut line); let _: i32 = line.parse().unwrap(); }"#;
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::super::read_line_without_trim::lower(&node))
        .collect();
    assert_eq!(sites.len(), 1);
}
