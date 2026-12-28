use crate::manual_flatten;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn optional_items_in_loop() {
    let source = SourceFile::parse(
        "fn main() { for n in values { if let Some(y) = n { consume(y); } } }",
        Edition::Edition2024,
    )
    .tree();
    let sites: Vec<_> = source
        .syntax()
        .descendants()
        .filter_map(|node| {
            ast::ForExpr::cast(node.clone()).and_then(|_| manual_flatten::lower(&node))
        })
        .collect();
    assert_eq!(sites.len(), 1);
    let clean = SourceFile::parse(
        "fn main() { for n in values { if let None = n { consume(n); } } }",
        Edition::Edition2024,
    )
    .tree();
    assert!(
        clean
            .syntax()
            .descendants()
            .filter_map(
                |node| ast::ForExpr::cast(node.clone()).and_then(|_| manual_flatten::lower(&node))
            )
            .next()
            .is_none()
    );
}
