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
    if block.statements().next().is_some() {
        return None;
    }
    let ast::Expr::AwaitExpr(awaited) = block.tail_expr()? else {
        return None;
    };
    let future = awaited.expr()?;
    let direct_future = matches!(&future, ast::Expr::PathExpr(_));
    let inner_async_future = matches!(&future, ast::Expr::BlockExpr(inner) if is_conservative_inner_async(inner));
    if !direct_future && !inner_async_future {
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

fn is_conservative_inner_async(block: &ast::BlockExpr) -> bool {
    if block.async_token().is_none() || block.statements().next().is_some() {
        return false;
    }
    let Some(tail) = block.tail_expr() else {
        return false;
    };
    matches!(&tail, ast::Expr::Literal(_))
        || tail
            .syntax()
            .descendants()
            .any(|node| ast::AwaitExpr::can_cast(node.kind()))
}

#[cfg(test)]
#[path = "tests/redundant_async_block.rs"]
mod tests;
