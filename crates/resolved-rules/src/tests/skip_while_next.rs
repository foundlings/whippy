use ra_ap_syntax::AstNode as _;
use crate::{iterator_steps::control, skip_while_next};

#[test]
fn standard_skip_while_then_next_is_selected() {
    control(
        |node| skip_while_next::lower(&ra_ap_syntax::ast::MethodCallExpr::cast(node.clone())?),
        "fn f(values: [u8; 2]) { let _ = values.iter().skip_while(|value| **value == 0).next(); }",
        Some("values.iter().skip_while(|value| **value == 0).next()"),
    );
}

#[test]
fn custom_skip_while_shape_is_left_for_worker_resolution() {
    control(
        |node| skip_while_next::lower(&ra_ap_syntax::ast::MethodCallExpr::cast(node.clone())?),
        "struct X; impl X { fn skip_while(self) -> Self { self } fn next(&self) {} } fn f(x: X) { x.skip_while().next(); }",
        Some("x.skip_while().next()"),
    );
}
