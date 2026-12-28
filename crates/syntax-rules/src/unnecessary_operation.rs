//! Report a constructor or operator statement that only evaluates its inner operands.
use crate::discarded_expression::Discard;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_operation",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(value: &Discard) -> Option<Candidate> {
    let Discard::UnnecessaryOperation(range) = value else {
        return None;
    };
    Some(Candidate {
        lint: &LINT,
        range: *range,
        message: "unnecessary operation",
    })
}

#[cfg(test)]
#[path = "tests/unnecessary_operation.rs"]
mod tests;
