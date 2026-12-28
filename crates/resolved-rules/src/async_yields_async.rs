use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::FutureCheck;
use whippy_levels::{Level, Lint};

use crate::future_site::Site;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::async_yields_async",
    groups: &["clippy::all", "clippy::default", "clippy::correctness"],
    default: Level::Deny,
};

#[must_use]
pub fn lower(block: &ast::BlockExpr) -> Option<Site> {
    block.async_token()?;
    let expression = block.tail_expr()?;
    if block.statements().next().is_some() || matches!(expression, ast::Expr::AwaitExpr(_)) {
        return None;
    }

    Some(Site {
        queried: expression.syntax().text_range(),
        range: expression.syntax().text_range(),
        lint: &LINT,
        proof: FutureCheck::Expression,
        message: "an async construct yields a type which is itself awaitable",
    })
}

#[cfg(test)]
#[path = "tests/async_yields_async.rs"]
mod tests;
