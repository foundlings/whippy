use ra_ap_syntax::AstNode as _;
use crate::{by_ref_peekable_peek, iterator_steps::control};

#[test]
fn standard_by_ref_peek_chain_is_selected() {
    control(
        |node| by_ref_peekable_peek::lower(&ra_ap_syntax::ast::MethodCallExpr::cast(node.clone())?),
        "fn f(iter: &mut std::slice::Iter<'_, u8>) { let _ = iter.by_ref().peekable().peek(); }",
        Some("iter.by_ref().peekable().peek()"),
    );
}

#[test]
fn missing_by_ref_is_left_alone() {
    control(
        |node| by_ref_peekable_peek::lower(&ra_ap_syntax::ast::MethodCallExpr::cast(node.clone())?),
        "fn f(iter: std::slice::Iter<'_, u8>) { let _ = iter.peekable().peek(); }",
        None,
    );
}
