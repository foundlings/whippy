use super::lower;
use crate::iterator_steps::control;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};

#[test]
fn written_method_shape() {
    let method = |node: &SyntaxNode| lower(&ast::MethodCallExpr::cast(node.clone())?);
    control(
        method,
        "fn run() { it.filter(predicate).next_back(); }",
        Some("it.filter"),
    );
    control(method, "fn run() { it.filter().next(); }", None);
}
