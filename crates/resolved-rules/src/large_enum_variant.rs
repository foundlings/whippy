use crate::{Enumeration, ask};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::large_enum_variant",
    groups: &["clippy::perf", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn question(site: Enumeration) -> Ask {
    ask(site.asked, Want::VariantSizes)
}

/// The largest variant may exceed the next one by at most the threshold.
#[must_use]
pub fn check(site: Enumeration, facts: &Facts, threshold: u64) -> Option<Candidate> {
    let [largest, next, ..] = facts.sizes(question(site).span)? else {
        return None;
    };
    (largest.saturating_sub(*next) > threshold).then_some(Candidate {
        lint: &LINT,
        range: site.range,
        message: "large size difference between variants",
    })
}
