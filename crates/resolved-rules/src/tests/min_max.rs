use super::*;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

fn lowers(expression: &str) -> bool {
    let source = format!("fn f(x: i32) {{ let _ = {expression}; }}");
    SourceFile::parse(&source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .any(|call| Site::lower(&call, call.syntax()).is_some())
}

#[test]
fn requires_opposed_min_max_with_inner_and_outer_values() {
    assert!(lowers("x.max(100).min(0)"));
    assert!(!lowers("x.max(100).min(200)"));
    assert!(!lowers("x.max(100).max(0)"));
}
