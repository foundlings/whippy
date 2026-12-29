use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn requires_the_direct_iter_cloned_collect_chain() {
    let source = SourceFile::parse(
        "fn run(values: Vec<i32>) { let _: Vec<_> = values.iter().cloned().collect(); let _ = values.iter().collect::<Vec<_>>(); }",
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
