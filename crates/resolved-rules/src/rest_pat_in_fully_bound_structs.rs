//! Redundant rest patterns in fully bound local structs.
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, RecordFields, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::rest_pat_in_fully_bound_structs",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(site: &crate::unnecessary_rest_pattern::Site, facts: &Facts) -> Option<Candidate> {
    matches!(
        facts.answer(site.ask().span, Want::RecordFields),
        Some(whippy_evidence::Answer::RecordFields(
            RecordFields::CompleteStruct
        ))
    )
    .then_some(Candidate {
        lint: &LINT,
        range: site.range,
        message: "unnecessary use of `..` pattern in struct binding. All fields were already bound",
    })
}

#[cfg(test)]
#[path = "tests/rest_pat_in_fully_bound_structs.rs"]
mod tests;
