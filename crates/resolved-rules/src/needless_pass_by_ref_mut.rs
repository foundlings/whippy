use crate::{ask, NeedlessMutableVecReference};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::needless_pass_by_ref_mut",
    groups: &["clippy::nursery"],
    default: whippy_levels::Level::Allow,
};

#[must_use]
pub fn question(site: NeedlessMutableVecReference) -> Ask {
    ask(site.binding, Want::NeedlessMutableVecReference)
}

#[must_use]
pub fn check(site: NeedlessMutableVecReference, facts: &Facts) -> Option<Candidate> {
    let asked = question(site);
    facts.holds(asked.span, asked.want).then_some(Candidate {
        lint: &LINT,
        range: site.range,
        message: "this parameter is a mutable reference but is not used mutably",
    })
}

#[cfg(test)]
#[path = "tests/needless_pass_by_ref_mut.rs"]
mod tests;
