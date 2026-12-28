use crate::iterator_steps::{Site, inner, no_arguments};
use ra_ap_syntax::ast;
use whippy_evidence::IteratorCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::skip_while_next",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if !no_arguments(call, "next") {
        return None;
    }
    let skip = inner(call)?;
    if !skip
        .name_ref()
        .is_some_and(|name| name.text() == "skip_while")
    {
        return None;
    }
    Some(Site::on_call(
        call,
        &LINT,
        IteratorCheck::SkipWhileNext,
        "called `skip_while(<p>).next()` on an `Iterator`",
    ))
}

#[cfg(test)]
#[path = "tests/skip_while_next.rs"]
mod tests;
