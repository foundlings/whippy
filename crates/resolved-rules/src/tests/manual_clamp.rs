use super::*;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn lowers(expression: &str) -> bool {
    let source = format!("fn f(x: i32) {{ let _ = {expression}; }}");
    SourceFile::parse(&source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::IfExpr::cast)
        .any(|branch| Site::lower(&branch).is_some())
}

#[test]
fn nested_comparisons_must_return_their_bound_or_input() {
    assert!(lowers("if x > 10 { 10 } else if x < 3 { 3 } else { x }"));
    assert!(!lowers("if x > 10 { 10 } else if y < 3 { 3 } else { x }"));
    assert!(!lowers("if x > 3 { 10 } else if x < 3 { 3 } else { x }"));
}
