use ra_ap_syntax::SyntaxNode;
use whippy_candidate::Candidate;
use whippy_resolved_rules::SourceEdit;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::mut_mut",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub candidate: Candidate,
    pub edit: SourceEdit,
}

#[must_use]
pub fn check(_node: &SyntaxNode) -> Option<Site> {
    None
}

#[cfg(test)]
#[path = "tests/mut_mut.rs"]
mod tests;
