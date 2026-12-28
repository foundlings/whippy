use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn reports_enabled_group_and_allows_disable() {
    let source = "#![warn(clippy::restriction)]\n#![allow(clippy::restriction)]";
    let count = SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Attr::cast)
        .filter_map(|attr| super::check(&attr))
        .count();
    assert_eq!(count, 1);
}
