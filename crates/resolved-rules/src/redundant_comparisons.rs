use ra_ap_syntax::ast::Ordering;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::ordered_comparisons::Comparison;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::redundant_comparisons",
    groups: &["clippy::all", "clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

pub(crate) fn check(comparison: Comparison) -> Option<Candidate> {
    if comparison.lhs != comparison.rhs {
        return None;
    }
    let left_redundant = if comparison.constants.is_eq() {
        !comparison.left_strict
    } else {
        match comparison.lhs {
            Ordering::Less => comparison.constants.is_gt(),
            Ordering::Greater => comparison.constants.is_lt(),
        }
    };
    Some(Candidate {
        lint: &LINT,
        range: comparison.range,
        message: if left_redundant {
            "left-hand side of `&&` operator has no effect"
        } else {
            "right-hand side of `&&` operator has no effect"
        },
    })
}

#[cfg(test)]
#[path = "tests/redundant_comparisons.rs"]
mod tests;
