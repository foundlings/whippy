use ra_ap_syntax::{TextRange, ast::ArithOp};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use whippy_evidence::Type;

use crate::operator_value::{Integer, Value, bare_type};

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

pub(crate) fn check_overloaded_product(
    range: TextRange,
    left: &Type,
    right: &Type,
    output: &Type,
    left_value: Option<&Value>,
    right_value: Option<&Value>,
) -> Option<Candidate> {
    let left_zero = is_literal_zero(left_value);
    let right_zero = is_literal_zero(right_value);
    let other = match (left_zero, right_zero) {
        (true, false) => right,
        (false, true) => left,
        (true, true) | (false, false) => return None,
    };
    let other = bare_type(other);
    if !matches!(other, Type::Adt { .. }) || other != bare_type(output) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range,
        message: "this operation will always return zero. This is likely not the intended outcome",
    })
}

fn is_literal_zero(value: Option<&Value>) -> bool {
    matches!(
        value,
        Some(Value::IntegerLiteral {
            magnitude: 0,
            ..
        })
    )
}

#[cfg(test)]
#[path = "tests/erasing_op.rs"]
mod tests;
