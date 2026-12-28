use crate::{
    extraction::ungroup,
    iterator_steps::{Site, no_arguments},
};
use ra_ap_syntax::ast;
use whippy_evidence::IteratorCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iter_next_loop",
    groups: &["clippy::all", "clippy::default", "clippy::correctness"],
    default: Level::Deny,
};

#[must_use]
pub fn lower(expression: &ast::ForExpr) -> Option<Site> {
    let ast::Expr::MethodCallExpr(next) = ungroup(expression.iterable()?)? else {
        return None;
    };
    no_arguments(&next, "next").then(|| {
        Site::on_call(
            &next,
            &LINT,
            IteratorCheck::Next,
            "iterating over `Iterator::next()` visits at most one item",
        )
    })
}

#[cfg(test)]
#[path = "tests/iter_next_loop.rs"]
mod tests;
