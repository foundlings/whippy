use ra_ap_syntax::{TextRange, ast::ArithOp};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::operator_value::Integer;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::erasing_op",
    groups: &["clippy::all", "clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

pub(crate) fn check(
    range: TextRange,
    op: ArithOp,
    left: Option<Integer>,
    right: Option<Integer>,
) -> Option<Candidate> {
    let left_zero = left.is_some_and(Integer::zero);
    let right_zero = right.is_some_and(Integer::zero);
    let erases = match op {
        ArithOp::Mul | ArithOp::BitAnd => left_zero || right_zero,
        ArithOp::Div => left_zero,
        ArithOp::Add
        | ArithOp::Sub
        | ArithOp::Rem
        | ArithOp::Shl
        | ArithOp::Shr
        | ArithOp::BitOr
        | ArithOp::BitXor => false,
    };
    erases.then_some(Candidate {
        lint: &LINT,
        range,
        message: "this operation will always return zero. This is likely not the intended outcome",
    })
}

#[cfg(test)]
#[path = "tests/erasing_op.rs"]
mod tests;
