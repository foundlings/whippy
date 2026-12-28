use crate::documentation::Document;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::empty_docs",
    groups: &["clippy::suspicious", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(document: &Document) -> Option<Candidate> {
    Some(Candidate {
        lint: &LINT,
        range: document.empty()?,
        message: "empty doc comment",
    })
}

#[cfg(test)]
#[path = "tests/empty_docs.rs"]
mod tests;
