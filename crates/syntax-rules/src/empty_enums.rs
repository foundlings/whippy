use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::empty_enums",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

#[must_use]
pub fn check(_node: &SyntaxNode) -> Option<Candidate> {
    None
}

#[cfg(test)]
#[path = "tests/empty_enums.rs"]
mod tests;
