use crate::bit_mask::{Operation, Proven, Test};
use ra_ap_syntax::TextRange;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::verbose_bit_mask",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub(crate) fn check(proof: &Proven, range: TextRange) -> Option<Candidate> {
    if proof.operation != Operation::And
        || !matches!(proof.test, Test::Equal)
        || proof.value != 0
        || proof.mask <= 1
        || proof.mask.leading_zeros() != proof.mask.count_zeros()
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range,
        message: "bit mask could be simplified with a call to `trailing_zeros`",
    })
}

#[cfg(test)]
#[path = "tests/verbose_bit_mask.rs"]
mod tests;
