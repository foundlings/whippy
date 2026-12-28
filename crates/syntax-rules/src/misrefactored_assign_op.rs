//! A compound assignment repeats its own operation on the destination.
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::misrefactored_assign_op",
    groups: &["clippy::suspicious", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

use crate::assignment_syntax::{Assignment, commutative, same_place};
use ra_ap_syntax::{SyntaxNode, ast};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let assignment = Assignment::lower(node)?;
    let operator = assignment.operator?;
    let ast::Expr::BinExpr(operation) = &assignment.value else {
        return None;
    };
    if operation.op_kind()? != ast::BinaryOp::ArithOp(operator) {
        return None;
    }
    let (left, right) = (operation.lhs()?, operation.rhs()?);
    (same_place(&assignment.target, &left)
        || commutative(operator) && same_place(&assignment.target, &right))
    .then_some(Candidate {
        lint: &LINT,
        range: assignment.range,
        message: "variable appears on both sides of an assignment operation",
    })
}

#[cfg(test)]
#[path = "tests/misrefactored_assign_op.rs"]
mod tests;
