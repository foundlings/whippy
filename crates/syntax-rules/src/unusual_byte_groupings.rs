use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::digit_grouping::{GroupingIssue, Issue};

static LINT: Lint<'static> = Lint {
    name: "clippy::unusual_byte_groupings",
    groups: &["clippy::all", "clippy::style", "clippy::default"],
    default: Level::Warn,
};

#[must_use]
pub fn check(grouping: &GroupingIssue) -> Option<Candidate> {
    (grouping.issue == Issue::Unusual).then_some(Candidate {
        lint: &LINT,
        range: grouping.range,
        message: "digits of hex, binary or octal literal not in groups of equal size",
    })
}

#[cfg(test)]
#[path = "tests/unusual_byte_groupings.rs"]
mod tests;
