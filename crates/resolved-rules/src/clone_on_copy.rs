use crate::{Cloning, ask};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::clone_on_copy",
    groups: &["clippy::complexity", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn question(site: Cloning) -> Ask {
    ask(site.range, Want::CopyClone)
}

#[must_use]
pub fn check(site: Cloning, facts: &Facts) -> Option<Candidate> {
    let asked = question(site);
    facts.holds(asked.span, asked.want).then_some(Candidate {
        lint: &LINT,
        range: site.range,
        message: "using `clone` on a type which implements the `Copy` trait",
    })
}

#[cfg(test)]
#[path = "tests/clone_on_copy.rs"]
mod tests;
