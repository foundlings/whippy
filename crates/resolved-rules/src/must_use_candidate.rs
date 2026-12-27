use crate::{Computing, ask};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::must_use_candidate",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

#[must_use]
pub fn question(site: Computing) -> Ask {
    ask(site.name, Want::MustUseCandidate)
}

#[must_use]
pub fn check(site: Computing, facts: &Facts) -> Option<Candidate> {
    let asked = question(site);
    facts.holds(asked.span, asked.want).then_some(Candidate {
        lint: &LINT,
        range: site.name,
        message: "this function could have a `#[must_use]` attribute",
    })
}
