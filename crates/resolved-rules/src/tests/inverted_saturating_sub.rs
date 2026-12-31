use super::*;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use std::collections::BTreeSet;

fn lowers(expression: &str) -> bool {
    let source = format!("fn f(a: u32, b: u32) {{ let _ = {expression}; }}");
    SourceFile::parse(&source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::IfExpr::cast)
        .any(|branch| Site::lower(&branch).is_some())
}

fn asks(expression: &str) -> Vec<Ask> {
    let source = format!("fn f(a: u32, b: u32) {{ let _ = {expression}; }}");
    let parsed = SourceFile::parse(&source, Edition::Edition2024);
    let Some(site) = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::IfExpr::cast)
        .find_map(|branch| Site::lower(&branch))
    else {
        return Vec::new();
    };
    site.asks()
}

#[test]
fn subtraction_operands_must_reverse_the_guard() {
    assert!(lowers("if a > b { b - a } else { 0 }"));
    assert!(!lowers("if a > b { a - b } else { 0 }"));
    assert!(!lowers("if a > b { b - a } else { 1 }"));
}

#[test]
fn repeated_arithmetic_operands_must_match_structurally() {
    assert!(lowers("if b * 2 <= a { 0 } else { a - b * 2 }"));
    assert!(lowers("if b <= a * 2 { 0 } else { a * 2 - b }"));
    assert!(lowers("if b + 3 <= a + 2 { 0 } else { (a + 2) - (b + 3) }"));
    assert!(!lowers("if b * 2 <= a { 0 } else { a - b * 3 }"));
    assert!(!lowers("if a < b { 0 } else { a - b }"));
    assert!(!lowers("if next() < a { 0 } else { a - next() }"));
}

#[test]
fn nested_primitive_operands_have_eight_unique_type_asks() {
    let asks = asks("if b * 2 <= a { 0 } else { a - b * 2 }");
    assert_eq!(asks.len(), 8);
    let unique = asks.iter().copied().collect::<BTreeSet<_>>();
    assert_eq!(unique.len(), 8);
}
