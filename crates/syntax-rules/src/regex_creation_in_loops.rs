use whippy_candidate::Candidate;
use whippy_evidence::Facts;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::regex_creation_in_loops",
    groups: &["clippy::perf", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

#[must_use]
pub fn check(site: &super::regex_pattern::Site, facts: &Facts) -> Option<Candidate> {
    site.in_loop(facts)
}

#[cfg(test)]
#[path = "tests/regex_creation_in_loops.rs"]
mod tests;
