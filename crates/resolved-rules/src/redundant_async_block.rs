use ra_ap_syntax::{AstNode, ast, ast::HasArgList};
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
    let inner_async_future =
        matches!(&future, ast::Expr::BlockExpr(inner) if is_conservative_inner_async(inner));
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
    if block.move_token().is_some() || matches!(tail, ast::Expr::Literal(_)) {
        return true;
    }
    // Keep mixed expressions with other captures out of this syntax-only path.
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only a binary expression with a literal right side may be peeled."
    )]
    let awaited = match tail {
        ast::Expr::BinExpr(binary) if matches!(binary.rhs(), Some(ast::Expr::Literal(_))) => {
            binary.lhs()
        },
        other => Some(other),
    };
    let Some(ast::Expr::AwaitExpr(awaited)) = awaited else {
        return false;
    };
    match awaited.expr() {
        Some(ast::Expr::PathExpr(_)) => true,
        Some(ast::Expr::CallExpr(call)) => {
            matches!(call.expr(), Some(ast::Expr::PathExpr(_)))
                && call
                    .arg_list()
                    .is_some_and(|arguments| arguments.args().next().is_none())
        },
        _ => false,
    }
}

#[cfg(test)]
#[path = "tests/redundant_async_block.rs"]
mod tests;
