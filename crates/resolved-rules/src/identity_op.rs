use ra_ap_syntax::{TextRange, ast::ArithOp};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::operator_value::Integer;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::identity_op",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

pub(crate) fn check(
    range: TextRange,
    op: ArithOp,
    left: Option<Integer>,
    right: Option<Integer>,
    all_bits: impl FnOnce() -> bool,
) -> Option<Candidate> {
    let left_zero = left.is_some_and(Integer::zero);
    let right_zero = right.is_some_and(Integer::zero);
    let left_one = left.is_some_and(Integer::one);
    let right_one = right.is_some_and(Integer::one);
    let redundant = match op {
        ArithOp::Add | ArithOp::BitOr | ArithOp::BitXor => left_zero || right_zero,
        ArithOp::Sub | ArithOp::Shr => right_zero,
        ArithOp::Shl => right_zero && !left_one,
        ArithOp::Mul => left_one || right_one,
        ArithOp::Div => right_one,
        ArithOp::BitAnd => all_bits(),
        ArithOp::Rem => left?.magnitude() < right?.magnitude(),
    };
    redundant.then_some(Candidate {
        lint: &LINT,
        range,
        message: "this operation has no effect",
    })
}

#[cfg(test)]
#[path = "tests/identity_op.rs"]
mod tests;
