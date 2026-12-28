use super::lower;
use crate::iterator_steps::control;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};

#[test]
fn written_method_shape() {
    let method = |node: &SyntaxNode| lower(&ast::MethodCallExpr::cast(node.clone())?);
    control(method, "fn run() { it.nth(0); }", Some("it.nth"));
    control(method, "fn run() { it.nth(); }", None);
}
