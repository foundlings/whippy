use super::lower;
use crate::iterator_steps::control;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};

#[test]
fn written_method_shape() {
    let method = |node: &SyntaxNode| lower(&ast::MethodCallExpr::cast(node.clone())?);
    control(method, "fn run() { it.skip(2).next(); }", Some(".skip"));
    control(method, "fn run() { it.take(2).next(); }", None);
}
