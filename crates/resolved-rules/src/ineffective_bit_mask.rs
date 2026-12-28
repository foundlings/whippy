use crate::bit_mask::{Operation, Proven, Test};
use ra_ap_syntax::TextRange;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::ineffective_bit_mask",
    groups: &["clippy::all", "clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

pub(crate) fn check(p: &Proven, range: TextRange) -> Option<Candidate> {
    let (Test::Below(limit) | Test::AtLeast(limit)) = p.test else {
        return None;
    };
    // Only bits below the boundary's least significant set bit can change.
    if p.operation == Operation::And || limit == 0 || p.mask >= (1u128 << limit.trailing_zeros()) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range,
        message: "this comparison's result is unaffected by the bitwise operation",
    })
}

#[cfg(test)]
#[path = "tests/ineffective_bit_mask.rs"]
mod tests;
