use crate::{Calling, ask};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "forgetting_copy_types",
    groups: &[],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn question(site: Calling) -> Ask {
    ask(site.range, Want::ForgetsCopy)
}

#[must_use]
pub fn check(site: Calling, facts: &Facts) -> Option<Candidate> {
    let asked = question(site);
    facts.holds(asked.span, asked.want).then_some(Candidate {
        lint: &LINT,
        range: site.range,
        message: "calls to `std::mem::forget` with a value that implements `Copy` does nothing",
    })
}

#[cfg(test)]
#[path = "tests/forgetting_copy_types.rs"]
mod tests;
