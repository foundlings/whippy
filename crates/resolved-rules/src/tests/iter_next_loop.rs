use super::lower;
use crate::iterator_steps::control;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};

#[test]
fn written_loop_shape() {
    let loop_site = |node: &SyntaxNode| lower(&ast::ForExpr::cast(node.clone())?);
    control(
        loop_site,
        "fn run() { for _ in it.next() {} }",
        Some("it.next"),
    );
    control(loop_site, "fn run() { for _ in it {} }", None);
}
