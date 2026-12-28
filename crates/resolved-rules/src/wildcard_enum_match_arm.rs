use crate::{Matching, ask};
use ra_ap_syntax::{TextRange, TextSize};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want, Wildcard};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::wildcard_enum_match_arm",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

#[must_use]
pub fn question(site: Matching) -> Ask {
    ask(site.range, Want::Wildcard)
}

/// Report at the catch-all pattern.
#[must_use]
pub fn check(site: Matching, facts: &Facts) -> Option<Candidate> {
    let asked = question(site);
    let Answer::Wildcard(Wildcard::MultipleOrOpen { start }) =
        facts.answer(asked.span, asked.want)?
    else {
        return None;
    };
    Some(Candidate {
        lint: &LINT,
        range: TextRange::empty(TextSize::from(*start)),
        message: "wildcard match covers known enum variants",
    })
}
