use crate::iterator_steps::{Site, inner, no_arguments};
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_evidence::IteratorCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_next_back",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if !no_arguments(call, "next") {
        return None;
    }
    let rev = inner(call)?;
    no_arguments(&rev, "rev").then_some(())?;
    let receiver_end = rev.receiver()?.syntax().text_range().end();
    Some(Site::new(
        call.syntax(),
        TextRange::new(receiver_end, call.syntax().text_range().end()),
        &LINT,
        IteratorCheck::ReverseNext,
        "manual backwards iteration",
    ))
}

#[cfg(test)]
#[path = "tests/manual_next_back.rs"]
mod tests;
