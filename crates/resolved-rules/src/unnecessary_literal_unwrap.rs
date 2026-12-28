use crate::extraction::{Site, ungroup};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::Want;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unnecessary_literal_unwrap",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if !matches!(
        call.name_ref()?.text(),
        "unwrap"
            | "expect"
            | "unwrap_err"
            | "expect_err"
            | "unwrap_or"
            | "unwrap_or_default"
            | "unwrap_or_else"
            | "unwrap_unchecked"
            | "unwrap_err_unchecked"
    ) || !matches!(
        ungroup(call.receiver()?)?,
        ast::Expr::CallExpr(_) | ast::Expr::PathExpr(_)
    ) {
        return None;
    }
    Some(Site::new(
        call,
        call.syntax(),
        &LINT,
        Want::LiteralExtraction,
        "called an unwrap method on a known Option or Result variant",
    ))
}

#[cfg(test)]
#[path = "tests/unnecessary_literal_unwrap.rs"]
mod tests;
