//! Report expression statements made only from literal values and pure operators.
use crate::discarded_expression::Discard;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::no_effect",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(value: &Discard) -> Option<Candidate> {
    let Discard::NoEffect(range) = value else {
        return None;
    };
    Some(Candidate {
        lint: &LINT,
        range: *range,
        message: "statement with no effect",
    })
}

#[cfg(test)]
#[path = "tests/no_effect.rs"]
mod tests;
