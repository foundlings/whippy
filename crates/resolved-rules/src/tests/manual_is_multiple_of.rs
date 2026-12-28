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
fn matches_remainder_compared_with_zero() {
    assert!(lowers("x % 4 == 0"));
    assert!(lowers("x % 4 != 0"));
    assert!(lowers("x % 4 > 0"));
    assert!(lowers("0 < x % 4"));
    assert!(!lowers("0 > x % 4"));
    assert!(!lowers("x % 4 == 1"));
    assert!(!lowers("x % 0 == 0"));
}
