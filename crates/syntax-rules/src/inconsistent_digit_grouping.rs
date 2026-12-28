use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::digit_grouping::{GroupingIssue, Issue};

static LINT: Lint<'static> = Lint {
    name: "clippy::inconsistent_digit_grouping",
    groups: &["clippy::all", "clippy::style", "clippy::default"],
    default: Level::Warn,
};

#[must_use]
pub fn check(grouping: &GroupingIssue) -> Option<Candidate> {
    (grouping.issue == Issue::Inconsistent).then_some(Candidate {
        lint: &LINT,
        range: grouping.range,
        message: "digits grouped inconsistently by underscores",
    })
}

#[cfg(test)]
#[path = "tests/inconsistent_digit_grouping.rs"]
mod tests;
