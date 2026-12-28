use super::*;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn lowers(expression: &str) -> bool {
    let source = format!("fn f(a: u32, b: u32) {{ let _ = {expression}; }}");
    SourceFile::parse(&source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::IfExpr::cast)
        .any(|branch| Site::lower(&branch).is_some())
}

#[test]
fn subtraction_operands_must_reverse_the_guard() {
    assert!(lowers("if a > b { b - a } else { 0 }"));
    assert!(!lowers("if a > b { a - b } else { 0 }"));
    assert!(!lowers("if a > b { b - a } else { 1 }"));
}
