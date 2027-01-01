//! `clippy::float_arithmetic` for written primitive floating-point operators.
use ra_ap_syntax::{SyntaxNode, TextRange};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::float_arithmetic",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

#[derive(Clone, Copy)]
pub struct Operation {
    pub range: TextRange,
}

impl Operation {
    #[must_use]
    pub fn lower(_node: &SyntaxNode) -> Option<Self> {
        None
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        Vec::new()
    }

    #[must_use]
    pub fn check(&self, _facts: &Facts) -> Option<Candidate> {
        None
    }

    pub fn checks<'a>(
        operations: impl Iterator<Item = &'a Self> + 'a,
        facts: &'a Facts,
    ) -> impl Iterator<Item = Candidate> + 'a {
        operations.filter_map(move |operation| operation.check(facts))
    }
}
