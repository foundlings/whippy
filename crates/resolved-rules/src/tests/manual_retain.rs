use super::Site;
use ra_ap_syntax::ast;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn self_replacement_is_required() {
    let source = SourceFile::parse(
        "fn f(mut xs: Vec<u8>) { xs = xs.into_iter().filter(|x| *x > 0).collect(); let ys = xs.into_iter().filter(|x| *x > 0).collect(); }",
        Edition::Edition2024,
    );
    let sites: Vec<_> = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::BinExpr::cast)
        .filter_map(|assignment| Site::lower(&assignment))
        .collect();
    assert_eq!(sites.len(), 1);
}
