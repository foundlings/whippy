use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::digit_grouping::{GroupingIssue, Issue};

static LINT: Lint<'static> = Lint {
    name: "clippy::large_digit_groups",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn check(grouping: &GroupingIssue) -> Option<Candidate> {
    (grouping.issue == Issue::Large).then_some(Candidate {
        lint: &LINT,
        range: grouping.range,
        message: "digit groups should be smaller",
    })
}

#[cfg(test)]
#[path = "tests/large_digit_groups.rs"]
mod tests;
