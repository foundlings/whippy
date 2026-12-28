use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn checks_only_reordered_shorthand_fields() {
    let file = SourceFile::parse(
        "struct Point { x: u8, y: u8 } fn build(x: u8, y: u8) { Point { x, y }; Point { y, x }; Point { y: y, x }; }",
        Edition::Edition2024,
    );
    let tree = file.tree();
    let structure = tree.syntax().descendants().find_map(ast::Struct::cast);
    let findings: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::RecordExpr::cast)
        .filter_map(|expression| super::check(&expression, |_| structure.clone()))
        .map(|result| tree.syntax().text().slice(result.range).to_string())
        .collect();
    assert_eq!(findings, ["y, x"]);
}
