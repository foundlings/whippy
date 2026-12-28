use crate::iterator_steps::{Site, argument, inner, no_arguments};
use ra_ap_syntax::{ast};
use whippy_evidence::IteratorCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iter_nth",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

const MESSAGE: &str = "called `.iter().nth()` or `.iter_mut().nth()` on a sequence";

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    argument(call, "nth")?;
    let iter = inner(call)?;
    if !no_arguments(&iter, "iter") && !no_arguments(&iter, "iter_mut") {
        return None;
    }
    Some(Site::on_call(
        call,
        &LINT,
        IteratorCheck::CollectionNth,
        MESSAGE,
    ))
}

#[cfg(test)]
#[path = "tests/iter_nth.rs"]
mod tests;
