use crate::iterator_steps::{Site, argument};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::IteratorCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iter_skip_zero",
    groups: &["clippy::all", "clippy::default", "clippy::correctness"],
    default: Level::Deny,
};

const MESSAGE: &str = "usage of `.skip(0)`";

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let arg = argument(call, "skip")?;
    Some(Site::new(
        call.syntax(),
        arg.syntax().text_range(),
        &LINT,
        IteratorCheck::SkipZero,
        MESSAGE,
    ))
}

#[cfg(test)]
#[path = "tests/iter_skip_zero.rs"]
mod tests;
