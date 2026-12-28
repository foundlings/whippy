use crate::{Kind, Reference};
use whippy_candidate::Candidate;
use whippy_clippy_config::settings::Settings;
use whippy_evidence::Facts;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::missing_enforced_import_renames",
    groups: &["clippy::style", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn check(reference: &Reference, facts: &Facts, settings: &Settings) -> Option<Candidate> {
    if reference.kind != Kind::Import {
        return None;
    }
    let imported = facts.listed(reference.ask().span)?;
    let rename = settings.enforced_import_renames.iter().find(|entry| entry.path == imported)?;
    let actual = facts
        .renames
        .iter()
        .find(|(from, _)| from == &reference.name)
        .map(|(_, to)| to.as_str());
    (actual != Some(rename.rename.as_str()) && actual != Some("_")).then_some(Candidate {
        lint: &LINT,
        range: reference.range,
        message: "this import should be renamed",
    })
}

#[cfg(test)]
#[path = "tests/missing_enforced_import_renames.rs"]
mod tests;
