use super::lower;
use crate::iterator_steps::control;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};

#[test]
fn written_method_shape() {
    let method = |node: &SyntaxNode| lower(&ast::MethodCallExpr::cast(node.clone())?);
    control(
        method,
        "fn run() { it.iter_mut().nth(2); }",
        Some("it.iter_mut"),
    );
    control(method, "fn run() { it.into_iter().nth(2); }", None);
}
