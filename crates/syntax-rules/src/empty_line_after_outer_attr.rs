//! A blank line can hide that an outer attribute applies to the next item.
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::attachment_gap::{Attachment, Gap};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::empty_line_after_outer_attr",
    groups: &["clippy::suspicious", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(gap: &Gap) -> Option<Candidate> {
    matches!(gap.kind, Attachment::Attribute).then_some(Candidate {
        lint: &LINT,
        range: gap.range,
        message: if gap.blank_lines == 1 {
            "empty line after outer attribute"
        } else {
            "empty lines after outer attribute"
        },
    })
}

#[cfg(test)]
#[path = "tests/empty_line_after_outer_attr.rs"]
mod tests;
