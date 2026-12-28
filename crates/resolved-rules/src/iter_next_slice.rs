use crate::iterator_steps::{Site, inner, no_arguments};
use ra_ap_syntax::{AstNode, ast, ast::HasArgList};
use whippy_evidence::IteratorCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iter_next_slice",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if !no_arguments(call, "next") {
        return None;
    }
    let call_range = call.syntax().text_range();
    let in_for_iterable = call
        .syntax()
        .ancestors()
        .filter_map(ast::ForExpr::cast)
        .any(|loop_| {
            loop_
                .iterable()
                .is_some_and(|iterable| iterable.syntax().text_range().contains_range(call_range))
        });
    if in_for_iterable {
        return None;
    }
    let iter = inner(call)?;
    if !iter
        .name_ref()
        .is_some_and(|name| matches!(name.text(), "iter" | "iter_mut"))
        || iter.arg_list()?.args().next().is_some()
    {
        return None;
    }
    Some(Site::on_call(
        call,
        &LINT,
        IteratorCheck::SliceIteratorNext,
        "using `.iter().next()` on a slice-like value",
    ))
}

#[cfg(test)]
#[path = "tests/iter_next_slice.rs"]
mod tests;
