use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::digit_grouping::{GroupingIssue, Issue};

static LINT: Lint<'static> = Lint {
    name: "clippy::unreadable_literal",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn check(grouping: &GroupingIssue) -> Option<Candidate> {
    (grouping.issue == Issue::Unreadable).then_some(Candidate {
        lint: &LINT,
        range: grouping.range,
        message: "long literal lacking separators",
    })
}

#[cfg(test)]
#[path = "tests/unreadable_literal.rs"]
mod tests;
