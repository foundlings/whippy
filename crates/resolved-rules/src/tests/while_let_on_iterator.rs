use super::lower;
use crate::iterator_steps::control;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};

#[test]
fn written_loop_shape() {
    let loop_site = |node: &SyntaxNode| lower(&ast::WhileExpr::cast(node.clone())?);
    control(
        loop_site,
        "fn run() { 'items: while let Some(x) = it.next() {} }",
        Some("'items"),
    );
    control(loop_site, "fn run() { while it.next().is_some() {} }", None);
}
