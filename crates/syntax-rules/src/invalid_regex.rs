use whippy_candidate::Candidate;
use whippy_evidence::Facts;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::invalid_regex",
    groups: &["clippy::correctness", "clippy::all", "clippy::default"],
    default: Level::Deny,
};

#[must_use]
pub fn check(site: &super::regex_pattern::Site, facts: &Facts) -> Option<Candidate> {
    site.invalid(facts)
}

#[cfg(test)]
#[path = "tests/invalid_regex.rs"]
mod tests;
