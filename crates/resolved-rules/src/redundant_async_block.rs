use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::FutureCheck;
use whippy_levels::{Level, Lint};

use crate::future_site::Site;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::redundant_async_block",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(block: &ast::BlockExpr) -> Option<Site> {
    block.async_token()?;
    block.move_token()?;
    if block.statements().next().is_some() {
        return None;
    }
    let ast::Expr::AwaitExpr(awaited) = block.tail_expr()? else {
        return None;
    };
    let future = awaited.expr()?;
    if !matches!(&future, ast::Expr::PathExpr(_))
        && !matches!(&future, ast::Expr::BlockExpr(inner) if inner.async_token().is_some())
    {
        return None;
    }

    Some(Site {
        queried: future.syntax().text_range(),
        range: block.syntax().text_range(),
        lint: &LINT,
        proof: FutureCheck::Expression,
        message: "this async expression only awaits a single future",
    })
}

#[cfg(test)]
#[path = "tests/redundant_async_block.rs"]
mod tests;
