//! An assignment followed immediately by a unary operator can resemble a compound operator.
use ra_ap_syntax::ast;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::operator_spacing::AdjacentOperators;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::suspicious_assignment_formatting",
    groups: &["clippy::suspicious", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(site: &AdjacentOperators) -> Option<Candidate> {
    if site.binary != (ast::BinaryOp::Assignment { op: None }) {
        return None;
    }
    let message = match site.unary {
        ast::UnaryOp::Neg => {
            "this looks like you are trying to use `.. -= ..`, but you really are doing `.. = (- ..)`"
        },
        ast::UnaryOp::Deref => {
            "this looks like you are trying to use `.. *= ..`, but you really are doing `.. = (* ..)`"
        },
        ast::UnaryOp::Not => {
            "this looks like you are trying to use `.. != ..`, but you really are doing `.. = (! ..)`"
        },
    };
    Some(Candidate {
        lint: &LINT,
        range: site.range,
        message,
    })
}

#[cfg(test)]
#[path = "tests/suspicious_assignment_formatting.rs"]
mod tests;
