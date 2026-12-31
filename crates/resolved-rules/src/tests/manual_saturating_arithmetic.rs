use super::*;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn lowers(expression: &str) -> bool {
    let source = format!("fn f(x: u32) {{ let _ = {expression}; }}");
    SourceFile::parse(&source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .any(|call| Site::lower(&call, call.syntax()).is_some())
}

#[test]
fn requires_checked_arithmetic_and_a_boundary_fallback() {
    assert!(lowers("x.checked_add(1).unwrap_or(u32::MAX)"));
    assert!(lowers("x.checked_sub(1).unwrap_or_default()"));
    assert!(!lowers("x.checked_add(1).unwrap_or(0)"));
    assert!(!lowers("x.checked_add(1).unwrap_or(u32::MIN)"));
}
