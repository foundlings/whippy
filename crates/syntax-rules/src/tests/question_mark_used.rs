use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_levels::Level;

#[test]
fn identifies_each_written_try_expression_including_nested_uses() {
    let file = SourceFile::parse(
        "fn maybe(x: Option<Option<u8>>) -> Option<u8> { let n = x??; let y = Some(n)?; Some(Some(y)?) }",
        Edition::Edition2024,
    );
    let tree = file.tree();
    let findings: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|finding| tree.syntax().text().slice(finding.range).to_string())
        .collect();
    assert_eq!(findings, ["x??", "x?", "Some(n)?", "Some(y)?"]);
}

#[test]
fn is_an_allow_by_default_restriction_lint() {
    assert_eq!(super::LINT.default, Level::Allow);
    assert_eq!(super::LINT.groups, &["clippy::restriction"]);
}
