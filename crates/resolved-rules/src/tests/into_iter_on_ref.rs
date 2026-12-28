use super::lower;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn borrowed_receiver_only() {
    let source = SourceFile::parse(
        "fn f(xs: &Vec<u8>, owned: Vec<u8>) { xs.into_iter(); (&owned).into_iter(); owned.into_iter(); }",
        Edition::Edition2024,
    );
    let sites: Vec<_> = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| lower(&call))
        .collect();
    assert_eq!(sites.len(), 2);
    for site in sites {
        assert!(site.check(&whippy_evidence::Facts::default()).is_none());
    }
}
