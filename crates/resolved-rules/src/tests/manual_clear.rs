use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn requires_truncate_with_literal_zero() {
    let source = SourceFile::parse(
        "fn run(mut values: Vec<i32>, size: usize) { values.truncate(0); values.truncate(size); }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| ast::MethodCallExpr::cast(node).and_then(|call| Site::lower(&call)))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
}
