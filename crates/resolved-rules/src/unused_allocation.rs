use crate::{Calling, ask};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "unused_allocation",
    groups: &["unused"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn question(site: Calling) -> Ask {
    ask(site.range, Want::UnusedAllocation)
}

#[must_use]
pub fn check(site: Calling, facts: &Facts) -> Option<Candidate> {
    let asked = question(site);
    facts.holds(asked.span, asked.want).then_some(Candidate {
        lint: &LINT,
        range: site.range,
        message: "unnecessary allocation",
    })
}

#[cfg(test)]
#[path = "tests/unused_allocation.rs"]
mod tests;
