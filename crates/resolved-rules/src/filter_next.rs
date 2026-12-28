use crate::iterator_steps::{Site, argument, inner, no_arguments};
use ra_ap_syntax::{ast};
use whippy_evidence::IteratorCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::filter_next",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

const MESSAGE: &str = "called `filter(..).next()` or `filter(..).next_back()` on an iterator";

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if !no_arguments(call, "next") && !no_arguments(call, "next_back") {
        return None;
    }
    argument(&inner(call)?, "filter")?;
    Some(Site::on_call(
        call,
        &LINT,
        IteratorCheck::FilterNext,
        MESSAGE,
    ))
}

#[cfg(test)]
#[path = "tests/filter_next.rs"]
mod tests;
