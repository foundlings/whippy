use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Facts};
use whippy_levels::{Level, Lint};

use crate::mismatched_bit_width_type::Site;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_bit_width",
    groups: &["clippy::pedantic", "clippy::all"],
    default: Level::Allow,
};

#[must_use]
pub fn check(
    site: &Site,
    facts: &Facts,
    configured: Option<&str>,
    manifest: Option<(u64, u64)>,
) -> Option<Candidate> {
    let ask = site.manual_question(configured, manifest)?;
    matches!(facts.answer(ask.span, ask.want), Some(Answer::Holds(true))).then_some(Candidate {
        lint: &LINT,
        range: site.range,
        message: "manual implementation of `bit_width`",
    })
}

#[cfg(test)]
#[path = "tests/manual_bit_width.rs"]
mod tests;
