//! A plain assignment reads and writes the same stable place.
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::self_assignment",
    groups: &["clippy::correctness", "clippy::all", "clippy::default"],
    default: Level::Deny,
};

use crate::assignment_syntax::{Assignment, same_place};
use ra_ap_syntax::SyntaxNode;

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let assignment = Assignment::lower(node)?;
    (assignment.plain() && same_place(&assignment.target, &assignment.value)).then_some(Candidate {
        lint: &LINT,
        range: assignment.range,
        message: "assignment to the same place",
    })
}

#[cfg(test)]
#[path = "tests/self_assignment.rs"]
mod tests;
