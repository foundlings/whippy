use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{Expr, Ordering},
};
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
    conjunction: bool,
}

impl Site {
    #[must_use]
    pub fn lower(left: Expr, right: Expr, range: TextRange, conjunction: bool) -> Option<Self> {
        if crate::saturating_guard::in_constant_context(left.syntax())
            || !crate::written_msrv::supports_at(left.syntax(), (1, 35))
        {
            return None;
        }
        Some(Self {
            range,
            comparison: Conjunction::interval(left, right, range)?,
            conjunction,
        })
    }

    #[must_use]
    pub fn asks(&self) -> Vec<whippy_evidence::Ask> {
        self.comparison.asks()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let proof = self.comparison.prove_range(facts, self.conjunction)?;
        if proof.lhs == proof.rhs {
            return None;
        }
        let lower_strict = if self.conjunction {
            if proof.lhs == Ordering::Greater {
                proof.left_strict
            } else {
                proof.right_strict
            }
        } else if proof.lhs == Ordering::Less {
            proof.left_strict
        } else {
            proof.right_strict
        };
        if self.conjunction == lower_strict {
            return None;
        }
        let ordered = match (self.conjunction, proof.lhs) {
            (true, Ordering::Greater) => proof.constants.is_lt() || proof.constants.is_eq(),
            (true, Ordering::Less) => proof.constants.is_gt() || proof.constants.is_eq(),
            (false, Ordering::Greater) => proof.constants.is_gt(),
            (false, Ordering::Less) => proof.constants.is_lt(),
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
