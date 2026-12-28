use crate::iterator_steps::{Site, argument};
use ra_ap_syntax::{ast};
use whippy_evidence::IteratorCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iterator_step_by_zero",
    groups: &["clippy::all", "clippy::default", "clippy::correctness"],
    default: Level::Deny,
};

const MESSAGE: &str = "`Iterator::step_by(0)` will panic at runtime";

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    argument(call, "step_by")?;
    Some(Site::on_call(
        call,
        &LINT,
        IteratorCheck::StepByZero,
        MESSAGE,
    ))
}

#[cfg(test)]
#[path = "tests/iterator_step_by_zero.rs"]
mod tests;
