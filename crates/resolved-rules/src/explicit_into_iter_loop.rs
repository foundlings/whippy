use crate::iterator_steps::{Site, no_arguments};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::IteratorCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::explicit_into_iter_loop",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn lower(expression: &ast::ForExpr) -> Option<Site> {
    let ast::Expr::MethodCallExpr(call) = crate::extraction::ungroup(expression.iterable()?)?
    else {
        return None;
    };
    if !no_arguments(&call, "into_iter") || in_macro(call.syntax()) {
        return None;
    }
    let receiver = call.receiver()?;
    if matches!(
        crate::extraction::ungroup(receiver.clone()),
        Some(ast::Expr::MacroExpr(_) | ast::Expr::MethodCallExpr(_))
    ) {
        return None;
    }
    let range = call.syntax().text_range();
    let site = Site::new(
        call.syntax(),
        range,
        &LINT,
        IteratorCheck::ExplicitIntoIterLoop,
        "it is more concise to loop over containers instead of using explicit iteration methods",
    );
    let receiver_text = receiver.syntax().text().to_string();
    let edits = [
        (
            whippy_evidence::ReceiverAdjustment::None,
            receiver_text.clone(),
        ),
        (
            whippy_evidence::ReceiverAdjustment::Borrow,
            format!("&{receiver_text}"),
        ),
        (
            whippy_evidence::ReceiverAdjustment::BorrowMut,
            format!("&mut {receiver_text}"),
        ),
        (
            whippy_evidence::ReceiverAdjustment::Reborrow,
            format!("&*{receiver_text}"),
        ),
        (
            whippy_evidence::ReceiverAdjustment::ReborrowMut,
            format!("&mut *{receiver_text}"),
        ),
    ]
    .into_iter()
    .map(|(adjustment, replacement)| (adjustment, crate::SourceEdit { range, replacement }))
    .collect();
    Some(site.with_receiver_edits(edits))
}

fn in_macro(node: &SyntaxNode) -> bool {
    node.ancestors().any(|ancestor| {
        ast::MacroCall::can_cast(ancestor.kind()) || ast::MacroRules::can_cast(ancestor.kind())
    })
}

#[cfg(test)]
#[path = "tests/explicit_into_iter_loop.rs"]
mod tests;
