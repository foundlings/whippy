use ra_ap_syntax::{SyntaxNode, TextRange};
use whippy_candidate::Candidate;
use whippy_evidence::Facts;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "invalid_nan_comparisons",
    groups: &[],
    default: Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Comparison {
    pub range: TextRange,
}

impl Comparison {
    #[must_use]
    pub fn lower(_node: &SyntaxNode) -> Option<Self> {
        None
    }

    #[must_use]
    pub fn check(self, _facts: &Facts) -> Option<Candidate> {
        None
    }
}

#[cfg(test)]
#[path = "tests/invalid_nan_comparisons.rs"]
mod tests;
