//! A binary operator joined to a unary operator with a separated operand.
use ra_ap_syntax::ast;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::operator_spacing::AdjacentOperators;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::suspicious_unary_op_formatting",
    groups: &["clippy::suspicious", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(site: &AdjacentOperators) -> Option<Candidate> {
    if matches!(site.binary, ast::BinaryOp::Assignment { .. }) || !site.space_after_unary {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: site.range,
        message: "joined binary and unary operators look like a single operator",
    })
}

#[cfg(test)]
#[path = "tests/suspicious_unary_op_formatting.rs"]
mod tests;
