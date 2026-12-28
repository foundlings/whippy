//! Two-arm matches with a substantive fallback block.
use crate::single_match::{Fallback, TwoArms};
use whippy_candidate::Candidate;
use whippy_evidence::Facts;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::single_match_else",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn check(site: &TwoArms, facts: &Facts) -> Option<Candidate> {
    (matches!(site.fallback, Fallback::Block) && site.confirmed(facts))
        .then(|| site.candidate(&LINT))
}

#[cfg(test)]
#[path = "tests/single_match_else.rs"]
mod tests;
