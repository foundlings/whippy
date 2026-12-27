use crate::{Matching, ask};
use ra_ap_syntax::{TextRange, TextSize};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::match_same_arms",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

#[must_use]
pub fn question(site: Matching) -> Ask {
    ask(site.range, Want::SameArms)
}

/// One report per mergeable group, at its first arm.
pub fn check(site: Matching, facts: &Facts) -> impl Iterator<Item = Candidate> + '_ {
    let asked = question(site);
    facts
        .offsets(asked.span, asked.want)
        .iter()
        .map(|&start| Candidate {
            lint: &LINT,
            range: TextRange::empty(TextSize::from(start)),
            message: "these match arms have identical bodies",
        })
}
