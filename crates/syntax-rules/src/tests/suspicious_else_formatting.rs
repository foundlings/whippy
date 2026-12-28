use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn else_layout_with_comments_and_allman_braces() {
    let source = "fn f() { if a {} else\n{}; if a {}\nelse\n{}; if a {} else\n/* comment */ {}; if a {}\nelse\nif b {} }";
    let count = SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| check(&node, source))
        .count();
    assert_eq!(count, 2);
}
