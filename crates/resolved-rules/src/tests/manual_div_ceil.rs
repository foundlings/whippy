use super::*;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn lowers(expression: &str) -> bool {
    let source = format!("fn f(x: u32) {{ let _ = {expression}; }}");
    SourceFile::parse(&source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::BinExpr::cast)
        .any(|binary| Site::lower(&binary).is_some())
}

#[test]
fn matches_one_less_than_the_divisor() {
    assert!(lowers("(x + (8 - 1)) / 8"));
    assert!(lowers("(x + 7) / 8"));
    assert!(lowers("(7 + x) / 8"));
    assert!(lowers("(x + 8 - 1) / 8"));
    assert!(!lowers("(x + (7 - 1)) / 8"));
    assert!(!lowers("(x + 7) / 8"));
}
