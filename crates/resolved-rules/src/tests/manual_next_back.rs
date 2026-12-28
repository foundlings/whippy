use ra_ap_syntax::AstNode as _;
use crate::{iterator_steps::control, manual_next_back};

#[test]
fn reversed_range_next_is_selected() {
    control(
        |node| manual_next_back::lower(&ra_ap_syntax::ast::MethodCallExpr::cast(node.clone())?),
        "fn f() { let _ = (0..8).rev().next(); }",
        Some(".rev().next()"),
    );
}

#[test]
fn ordinary_next_is_left_alone() {
    control(
        |node| manual_next_back::lower(&ra_ap_syntax::ast::MethodCallExpr::cast(node.clone())?),
        "fn f() { let _ = (0..8).next(); }",
        None,
    );
}
