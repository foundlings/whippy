use ra_ap_syntax::{TextRange, ast::Expr};
use whippy_candidate::Candidate;
use whippy_evidence::Facts;
use whippy_levels::{Level, Lint};

use crate::ordered_comparisons::Conjunction;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_range_contains",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    comparison: Conjunction,
}

impl Site {
    pub fn lower(left: Expr, right: Expr, range: TextRange) -> Option<Self> {
        Some(Self {
            range,
            comparison: Conjunction::lower(left, right, range)?,
        })
    }

    pub fn asks(&self) -> Vec<whippy_evidence::Ask> {
        self.comparison.asks()
    }

    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let proof = self.comparison.prove(facts)?;
        if proof.lhs == proof.rhs {
            return None;
        }
        let ordered = match proof.lhs {
            ra_ap_syntax::ast::Ordering::Greater => {
                proof.constants.is_lt() || proof.constants.is_eq()
            },
            ra_ap_syntax::ast::Ordering::Less => proof.constants.is_gt() || proof.constants.is_eq(),
        };
        ordered.then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "manual range containment check",
        })
    }
}

#[cfg(test)]
#[path = "tests/manual_range_contains.rs"]
mod tests;
