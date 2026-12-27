use crate::{ask, ByValue};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::needless_pass_by_value",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

#[must_use]
pub fn question(site: ByValue) -> Ask {
    ask(site.binding, Want::ByValue)
}

#[must_use]
pub fn check(site: ByValue, facts: &Facts) -> Option<Candidate> {
    let asked = question(site);
    facts.holds(asked.span, asked.want).then_some(Candidate {
        lint: &LINT,
        range: site.range,
        message: "this argument is passed by value, but not consumed in the function body",
    })
}
