//! A closed enum has one remaining variant after complete unguarded patterns.
use crate::{Matching, ask};
use ra_ap_syntax::{TextRange, TextSize};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Facts, Want, Wildcard};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::match_wildcard_for_single_variants",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn check(site: Matching, facts: &Facts) -> Option<Candidate> {
    let query = ask(site.range, Want::Wildcard);
    let Answer::Wildcard(Wildcard::Single { start }) = facts.answer(query.span, query.want)? else {
        return None;
    };
    Some(Candidate {
        lint: &LINT,
        range: TextRange::empty(TextSize::from(*start)),
        message: "wildcard matches only a single variant and will also match any future added variants",
    })
}

#[cfg(test)]
#[path = "tests/match_wildcard_for_single_variants.rs"]
mod tests;
