use ra_ap_syntax::AstNode as _;
use crate::{iter_next_slice, iterator_steps::control};

#[test]
fn array_iterator_next_is_selected() {
    control(
        |node| iter_next_slice::lower(&ra_ap_syntax::ast::MethodCallExpr::cast(node.clone())?),
        "fn f(values: [u8; 2]) { let _ = values.iter().next(); }",
        Some("values.iter().next()"),
    );
}

#[test]
fn option_iterator_next_is_left_for_worker_type_evidence() {
    control(
        |node| iter_next_slice::lower(&ra_ap_syntax::ast::MethodCallExpr::cast(node.clone())?),
        "fn f(value: Option<u8>) { let _ = value.iter().next(); }",
        Some("value.iter().next()"),
    );
}
