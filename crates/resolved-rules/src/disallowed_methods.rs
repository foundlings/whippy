use crate::{Kind, Reference};
use whippy_candidate::Candidate;
use whippy_clippy_config::settings::Settings;
use whippy_evidence::Facts;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::disallowed_methods",
    groups: &["clippy::style", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn check(reference: &Reference, facts: &Facts, settings: &Settings) -> Option<Candidate> {
    if reference.kind == Kind::Import {
        return None;
    }
    let path = facts.listed(reference.ask().span)?;
    settings
        .disallowed_methods
        .iter()
        .any(|restriction| restriction.path == path)
        .then_some(Candidate {
            lint: &LINT,
            range: reference.range,
            message: "use of a disallowed method",
        })
}

#[cfg(test)]
#[path = "tests/disallowed_methods.rs"]
mod tests;
