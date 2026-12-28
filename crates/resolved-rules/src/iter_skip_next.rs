use crate::iterator_steps::{Site, argument, inner, no_arguments};
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_evidence::IteratorCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iter_skip_next",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

const MESSAGE: &str = "called `skip(..).next()` on an iterator";

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if !no_arguments(call, "next") {
        return None;
    }
    let skip = inner(call)?;
    argument(&skip, "skip")?;
    let base = skip.receiver()?;
    let range = TextRange::new(
        base.syntax().text_range().end(),
        call.syntax().text_range().end(),
    );
    Some(Site::new(
        call.syntax(),
        range,
        &LINT,
        IteratorCheck::SkipNext,
        MESSAGE,
    ))
}

#[cfg(test)]
#[path = "tests/iter_skip_next.rs"]
mod tests;
