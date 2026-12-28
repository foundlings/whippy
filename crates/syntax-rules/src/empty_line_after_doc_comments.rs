//! A blank line can hide that an outer doc comment documents the next item.
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::attachment_gap::{Attachment, Gap};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::empty_line_after_doc_comments",
    groups: &["clippy::suspicious", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(gap: &Gap) -> Option<Candidate> {
    matches!(gap.kind, Attachment::Documentation).then_some(Candidate {
        lint: &LINT,
        range: gap.range,
        message: if gap.blank_lines == 1 {
            "empty line after doc comment"
        } else {
            "empty lines after doc comment"
        },
    })
}

#[cfg(test)]
#[path = "tests/empty_line_after_doc_comments.rs"]
mod tests;
