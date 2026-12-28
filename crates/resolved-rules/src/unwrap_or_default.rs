use crate::extraction::{Site, ungroup};
use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList},
};
use whippy_evidence::Want;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unwrap_or_default",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let name = call.name_ref()?;
    if !matches!(name.text(), "unwrap_or" | "unwrap_or_else") {
        return None;
    }
    let mut arguments = call.arg_list()?.args();
    let fallback = ungroup(arguments.next()?)?;
    (arguments.next().is_none()
        && matches!(
            (name.text(), fallback),
            ("unwrap_or", ast::Expr::CallExpr(_))
                | (
                    "unwrap_or_else",
                    ast::Expr::PathExpr(_) | ast::Expr::ClosureExpr(_)
                )
        ))
    .then(|| {
        Site::new(
            call,
            name.syntax(),
            &LINT,
            Want::StandardDefaultFallback,
            "the fallback produces the default value",
        )
    })
}

#[cfg(test)]
#[path = "tests/unwrap_or_default.rs"]
mod tests;
