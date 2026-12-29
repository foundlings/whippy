use crate::iterator_steps::{Site, no_arguments};
use ra_ap_syntax::ast;
use whippy_evidence::IteratorCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::double_ended_iterator_last",
    groups: &["clippy::all", "clippy::default", "clippy::perf"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    no_arguments(call, "last").then_some(())?;
    Some(Site::on_call(
        call,
        &LINT,
        IteratorCheck::DoubleEndedLast,
        "called `Iterator::last` on a `DoubleEndedIterator`; this will needlessly iterate the entire iterator",
    ))
}

#[cfg(test)]
#[path = "tests/double_ended_iterator_last.rs"]
mod tests;
