use crate::doc_contract::{Safety, SafetyContract, Subject};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::missing_safety_doc",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[must_use]
pub fn check(site: SafetyContract) -> Option<Candidate> {
    if site.section {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: site.range,
        message: match site.subject {
            Subject::Function(Safety::Unsafe) => {
                "unsafe function's docs are missing a `# Safety` section"
            },
            Subject::Trait(Safety::Unsafe) => "docs for unsafe trait missing `# Safety` section",
            Subject::Field(Safety::Unsafe) => "docs for unsafe field missing `# Safety` section",
            Subject::Function(Safety::Safe)
            | Subject::Trait(Safety::Safe)
            | Subject::Field(Safety::Safe) => return None,
        },
    })
}

#[cfg(test)]
#[path = "tests/missing_safety_doc.rs"]
mod tests;
