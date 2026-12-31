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

#[test]
fn iterator_loop_has_a_machine_applicable_header_edit() {
    let loop_site = |node: &SyntaxNode| lower(&ast::WhileExpr::cast(node.clone())?);
    let source = "fn run() { let mut iter = [1_u8].into_iter(); while let Some(value) = iter.next() {} }";
    let tree = ra_ap_syntax::SourceFile::parse(source, ra_ap_syntax::Edition::Edition2024).tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| loop_site(&node))
        .expect("loop site exists");
    assert!(site.edit_question().is_some());
}
