use crate::iterator_steps::{Site, inner, no_arguments};
use ra_ap_syntax::{AstNode, ast, ast::HasArgList};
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

#[must_use]
pub fn lower_read_callback(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = call.name_ref()?;
    let name = method.text();
    if !matches!(name, "map" | "for_each" | "all" | "any") {
        return None;
    }
    let cloned = inner(call)?;
    if !no_arguments(&cloned, "cloned") {
        return None;
    }
    let mut arguments = call.arg_list()?.args();
    let callback = arguments.next()?;
    if arguments.next().is_some() || !ast::ClosureExpr::can_cast(callback.syntax().kind()) {
        return None;
    }
    Some(Site::on_call(
        call,
        &LINT,
        IteratorCheck::RedundantClonedCallback,
        "unneeded cloning of iterator items",
    ))
}

#[cfg(test)]
#[path = "tests/redundant_iter_cloned.rs"]
mod tests;
