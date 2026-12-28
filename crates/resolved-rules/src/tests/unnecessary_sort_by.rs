use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn recognizes_direct_comparison_only() {
    let source = SourceFile::parse(
        "fn run(mut values: Vec<i32>) { values.sort_by(|a, b| a.cmp(b)); values.sort_by(|a, b| b.cmp(a)); }",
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
