use ra_ap_syntax::AstNode as _;
use crate::{iterator_steps::control, redundant_iter_cloned};

#[test]
fn standard_filtered_items_are_not_cloned_for_count() {
    control(
        |node| {
            redundant_iter_cloned::lower(&ra_ap_syntax::ast::MethodCallExpr::cast(node.clone())?)
        },
        "fn f(values: Vec<String>) { let _ = values.iter().filter(|item| item.len() > 0).cloned().count(); }",
        Some("values.iter().filter(|item| item.len() > 0).cloned().count()"),
    );
}

#[test]
fn custom_count_and_clone_methods_are_not_selected() {
    crate::iterator_steps::rejected_method(
        |node| {
            redundant_iter_cloned::lower(&ra_ap_syntax::ast::MethodCallExpr::cast(node.clone())?)
        },
        "struct X; impl X { fn cloned(self) -> Self { self } fn count(self) -> usize { 0 } } fn f(x: X) { let _ = x.cloned().count(); }",
        "x.cloned().count()",
    );
}

#[test]
fn read_callbacks_are_selected_for_semantic_checks() {
    let lower = |node: &ra_ap_syntax::SyntaxNode| {
        redundant_iter_cloned::lower_read_callback(&ra_ap_syntax::ast::MethodCallExpr::cast(
            node.clone(),
        )?)
    };
    for (snippet, primary) in [
        (
            "values.iter().cloned().map(|item| item.len())",
            "values.iter().cloned().map(|item| item.len())",
        ),
        (
            "values.iter().cloned().for_each(|item| { let _ = item.len(); })",
            "values.iter().cloned().for_each(|item| { let _ = item.len(); })",
        ),
        (
            "values.iter().cloned().all(|item| item.len() > 0)",
            "values.iter().cloned().all(|item| item.len() > 0)",
        ),
        (
            "values.iter().cloned().any(|item| item.len() > 0)",
            "values.iter().cloned().any(|item| item.len() > 0)",
        ),
    ] {
        control(
            lower,
            &format!("fn f() {{ let _ = {snippet}; }}"),
            Some(primary),
        );
    }
}
