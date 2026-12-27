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
pub fn check<'a>(
    reference: &Reference,
    facts: &Facts,
    settings: &'a Settings,
) -> Option<(Candidate, Option<&'a str>)> {
    if reference.kind == Kind::Import {
        return None;
    }
    let path = facts.listed(reference.ask().span)?;
    let restriction = settings
        .disallowed_methods
        .iter()
        .find(|restriction| restriction.path == path)?;
    Some((
        Candidate {
            lint: &LINT,
            range: reference.range,
            message: "use of a disallowed method",
        },
        restriction.reason.as_deref(),
    ))
}

#[cfg(test)]
#[path = "tests/disallowed_methods.rs"]
mod tests;
