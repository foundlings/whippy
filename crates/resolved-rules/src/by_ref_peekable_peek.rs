use crate::iterator_steps::{Site, inner, no_arguments};
use ra_ap_syntax::ast;
use whippy_evidence::IteratorCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::by_ref_peekable_peek",
    groups: &["clippy::all", "clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if !no_arguments(call, "peek") {
        return None;
    }
    let peekable = inner(call)?;
    if !no_arguments(&peekable, "peekable") {
        return None;
    }
    let by_ref = inner(&peekable)?;
    no_arguments(&by_ref, "by_ref").then_some(())?;
    Some(Site::on_call(
        call,
        &LINT,
        IteratorCheck::ByRefPeekablePeek,
        "calling `.by_ref().peekable().peek()` will advance the underlying iterator and consume its first output",
    ))
}

#[cfg(test)]
#[path = "tests/by_ref_peekable_peek.rs"]
mod tests;
