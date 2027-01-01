use ra_ap_syntax::{SyntaxNode, TextRange};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};

pub struct Site {
    pub range: TextRange,
}

impl Site {
    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        std::iter::empty()
    }

    pub fn check(&self, _facts: &Facts) -> Option<Candidate> {
        None
    }
}

#[must_use]
pub fn lower(_node: &SyntaxNode) -> Option<Site> {
    None
}

#[cfg(test)]
#[path = "tests/option_if_let_else.rs"]
mod tests;
