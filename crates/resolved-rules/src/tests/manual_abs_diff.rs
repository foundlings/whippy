use super::*;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn lowers(expression: &str) -> bool {
    let source = format!("fn f(a: usize, b: usize) {{ let _ = {expression}; }}");
    SourceFile::parse(&source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::IfExpr::cast)
        .any(|branch| Site::lower(&branch).is_some())
}

#[test]
fn both_branches_subtract_opposite_stable_operands() {
    assert!(lowers("if a > b { a - b } else { b - a }"));
    assert!(lowers("if a < b { b - a } else { a - b }"));
    assert!(!lowers("if a > b { a - b } else { a - b }"));
}

#[test]
fn lowers_repeated_integer_literals_and_sum_operands() {
    assert!(lowers("if 5 > b { 5 - b } else { b - 5 }"));
    assert!(lowers(
        "if (a + b) > (c + d) { (a + b) - (c + d) } else { (c + d) - (a + b) }"
    ));
}
