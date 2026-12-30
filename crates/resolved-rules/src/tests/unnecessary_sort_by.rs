use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn recognizes_mirrored_candidates_except_direct_reverse() {
    let source = SourceFile::parse(
        "fn run(mut values: Vec<i32>) { values.sort_by(|a, b| a.cmp(b)); values.sort_by(|a, b| b.cmp(a)); values.sort_unstable_by(|a, b| a.cmp(b)); values.sort_by(|a, b| (a + 2).cmp(&(b + 2))); }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| ast::MethodCallExpr::cast(node).and_then(|call| Site::lower(&call)))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 3);
}
