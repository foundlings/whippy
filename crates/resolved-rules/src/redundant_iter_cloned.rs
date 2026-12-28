use crate::iterator_steps::{Site, inner, no_arguments};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::IteratorCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::redundant_iter_cloned",
    groups: &["clippy::all", "clippy::default", "clippy::perf"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if !no_arguments(call, "count") {
        return None;
    }
    let cloned = inner(call)?;
    no_arguments(&cloned, "cloned").then_some(())?;
    Some(Site::on_call(
        call,
        &LINT,
        IteratorCheck::RedundantClonedItems,
        "unneeded cloning of iterator items",
    ))
}

#[cfg(test)]
#[path = "tests/redundant_iter_cloned.rs"]
mod tests;
