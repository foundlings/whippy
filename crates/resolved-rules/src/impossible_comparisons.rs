use ra_ap_syntax::ast::Ordering;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::ordered_comparisons::Comparison;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::impossible_comparisons",
    groups: &["clippy::all", "clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

pub(crate) fn check(comparison: Comparison) -> Option<Candidate> {
    if comparison.lhs == comparison.rhs {
        return None;
    }
    let report = match comparison.lhs {
        Ordering::Less => !comparison.constants.is_gt(),
        Ordering::Greater => !comparison.constants.is_lt(),
    };
    report.then_some(Candidate {
        lint: &LINT,
        range: comparison.range,
        message: "boolean expression will never evaluate to 'true'",
    })
}

#[cfg(test)]
#[path = "tests/impossible_comparisons.rs"]
mod tests;
