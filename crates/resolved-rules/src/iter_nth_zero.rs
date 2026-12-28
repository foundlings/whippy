use crate::iterator_steps::{Site, argument};
use ra_ap_syntax::{ast};
use whippy_evidence::IteratorCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iter_nth_zero",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

const MESSAGE: &str = "called `.nth(0)` on a `std::iter::Iterator`, when `.next()` is equivalent";

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    argument(call, "nth")?;
    Some(Site::on_call(call, &LINT, IteratorCheck::NthZero, MESSAGE))
}

#[cfg(test)]
#[path = "tests/iter_nth_zero.rs"]
mod tests;
