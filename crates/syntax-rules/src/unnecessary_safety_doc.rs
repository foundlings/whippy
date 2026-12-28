use crate::doc_contract::{Safety, SafetyContract, Subject};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_safety_doc",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(site: SafetyContract) -> Option<Candidate> {
    if !site.section {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: site.range,
        message: match site.subject {
            Subject::Function(Safety::Safe) => {
                "safe function's docs have unnecessary `# Safety` section"
            },
            Subject::Trait(Safety::Safe) => {
                "docs for safe trait have unnecessary `# Safety` section"
            },
            Subject::Field(Safety::Safe) => {
                "field with `# Safety` documentation is not marked unsafe"
            },
            Subject::Function(Safety::Unsafe)
            | Subject::Trait(Safety::Unsafe)
            | Subject::Field(Safety::Unsafe) => return None,
        },
    })
}

#[cfg(test)]
#[path = "tests/unnecessary_safety_doc.rs"]
mod tests;
