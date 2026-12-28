use crate::{
    code_range,
    extraction::ungroup,
    iterator_steps::{Site, no_arguments},
};
use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasLoopBody},
};
use whippy_evidence::IteratorCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::while_let_on_iterator",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(expression: &ast::WhileExpr) -> Option<Site> {
    let ast::Expr::LetExpr(condition) = expression.condition()? else {
        return None;
    };
    if !matches!(condition.pat()?, ast::Pat::TupleStructPat(_)) {
        return None;
    }
    let ast::Expr::MethodCallExpr(next) = ungroup(condition.expr()?)? else {
        return None;
    };
    if !no_arguments(&next, "next") || expression.loop_body().is_none() {
        return None;
    }
    let range = TextRange::new(
        code_range(expression.syntax()).start(),
        condition.syntax().text_range().end(),
    );
    Some(Site::new(
        expression.syntax(),
        range,
        &LINT,
        IteratorCheck::WhileLet,
        "this loop could be written as a `for` loop",
    ))
}

#[cfg(test)]
#[path = "tests/while_let_on_iterator.rs"]
mod tests;
