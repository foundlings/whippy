use crate::{Discard, ask};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::let_underscore_must_use",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

#[must_use]
pub fn question(site: Discard) -> Ask {
    ask(site.value, Want::MustUse)
}

#[must_use]
pub fn check(site: Discard, facts: &Facts) -> Option<Candidate> {
    let asked = question(site);
    facts.holds(asked.span, asked.want).then_some(Candidate {
        lint: &LINT,
        range: site.range,
        message: "non-binding `let` on a `#[must_use]` value",
    })
}
