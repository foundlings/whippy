//! Standard Drop bounds on free-function type parameters and where predicates.
use ra_ap_syntax::{SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, StandardTrait, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "drop_bounds",
    groups: &[],
    default: Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(_node: &SyntaxNode) -> Option<Self> {
        None
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.range, Want::StandardTrait(StandardTrait::Drop))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        facts.holds(self.question().span, Want::StandardTrait(StandardTrait::Drop))
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "bounds of the form `T: Drop` are most likely incorrect",
            })
    }
}

#[cfg(test)]
#[path = "tests/drop_bounds.rs"]
mod tests;
