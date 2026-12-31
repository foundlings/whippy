//! Written adjacent unary negations that resemble a prefix decrement.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "double_negations",
    groups: &[],
    default: Level::Warn,
};

#[must_use]
pub fn check(_node: &SyntaxNode) -> Option<Candidate> {
    None
}

#[cfg(test)]
#[path = "tests/double_negations.rs"]
mod tests;
