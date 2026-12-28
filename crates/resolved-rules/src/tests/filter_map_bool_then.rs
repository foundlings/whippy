use super::lower;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn lowers_written_candidate() {
    let source = SourceFile::parse(
        "fn main() { it.filter_map(|x| x.then(|| x)); }",
        Edition::Edition2024,
    );
    assert!(
        source
            .tree()
            .syntax()
            .descendants()
            .filter_map(ast::MethodCallExpr::cast)
            .any(|call| lower(&call).is_some())
    );
}
