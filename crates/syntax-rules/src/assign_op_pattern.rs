//! Plain primitive assignment which repeats its destination in a binary operation.
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::assign_op_pattern",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

use crate::assignment_binding::primitive;
use crate::assignment_syntax::{Assignment, commutative, same_place};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let assignment = Assignment::lower(node)?;
    if !assignment.plain() {
        return None;
    }
    let ast::Expr::BinExpr(operation) = &assignment.value else {
        return None;
    };
    let ast::BinaryOp::ArithOp(operator) = operation.op_kind()? else {
        return None;
    };
    let (left, right) = (operation.lhs()?, operation.rhs()?);
    let target_type = primitive(&assignment.target)?;
    if !target_type.supports(operator) {
        return None;
    }
    let other = if same_place(&assignment.target, &left) {
        right
    } else if commutative(operator) && same_place(&assignment.target, &right) {
        left
    } else {
        return None;
    };
    let other_type = primitive(&other)?;
    if target_type != other_type
        || other
            .syntax()
            .descendants()
            .filter_map(ast::Expr::cast)
            .any(|part| same_place(&assignment.target, &part))
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: assignment.range,
        message: "manual implementation of an assign operation",
    })
}

#[cfg(test)]
#[path = "tests/assign_op_pattern.rs"]
mod tests;
