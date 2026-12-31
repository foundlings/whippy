use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::Want;

#[test]
fn requires_direct_iter_clone_or_copy_collect_chains() {
    let source = SourceFile::parse(
        "fn run(values: Vec<i32>) { let _: Vec<_> = values.iter().cloned().collect(); let _: Vec<_> = values.iter().copied().collect(); let _ = values.iter().filter(|_| true).cloned().collect::<Vec<_>>(); let _ = values.iter().collect::<Vec<_>>(); }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| ast::MethodCallExpr::cast(node).and_then(|call| Site::lower(&call)))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    let mut asks = Vec::new();
    sites[0].asks(&mut asks);
    assert_eq!(asks.len(), 1);
    assert_eq!(asks[0].want, Want::SliceVecCollect);
    assert!(sites[0]
        .check(&whippy_evidence::Facts::default())
        .is_none());
}
