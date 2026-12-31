use crate::extraction::Site;
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::Want;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::panicking_unwrap",
    groups: &["clippy::all", "clippy::correctness", "clippy::default"],
    default: whippy_levels::Level::Deny,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    (matches!(call.name_ref()?.text(), "unwrap" | "expect" | "unwrap_err")
        && call
            .syntax()
            .ancestors()
            .any(|node| ast::IfExpr::can_cast(node.kind())))
    .then(|| {
        Site::new(
            call,
            call.syntax(),
            &LINT,
            Want::PanickingExtraction,
            if matches!(call.receiver(), Some(ast::Expr::FieldExpr(_)))
                && call.name_ref().is_some_and(|name| name.text() == "unwrap")
            {
                "this call to `unwrap()` will always panic"
            } else {
                "this call will always panic because of the variant checked by the condition"
            },
        )
    })
}

#[cfg(test)]
#[path = "tests/panicking_unwrap.rs"]
mod tests;
