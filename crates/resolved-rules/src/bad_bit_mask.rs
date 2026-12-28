use crate::bit_mask::{Operation, Proven, Test};
use ra_ap_syntax::TextRange;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::bad_bit_mask",
    groups: &["clippy::all", "clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Evaluated,
    Clippy,
}

pub(crate) fn check(p: &Proven, range: TextRange, verdict: Verdict) -> Option<Candidate> {
    let outcome = match p.test {
        Test::Equal | Test::Unequal => {
            let equal = match p.operation {
                Operation::And if p.mask == 0 => p.value == 0,
                Operation::And if p.value & !p.mask != 0 => false,
                Operation::Or if p.mask & !p.value != 0 => false,
                Operation::And | Operation::Or | Operation::Xor => return None,
            };
            equal == matches!(p.test, Test::Equal)
        },
        Test::Below(limit) | Test::AtLeast(limit) => {
            let below = match p.operation {
                Operation::And if p.mask == 0 || p.mask < limit => limit > 0,
                Operation::Or if p.mask >= limit => false,
                Operation::Xor if p.mask == 0 && limit == 0 => false,
                Operation::And | Operation::Or | Operation::Xor => return None,
            };
            let result = below == matches!(p.test, Test::Below(_));
            // The pinned driver reverses the message for nonzero masks and
            // comparisons normalized from > or <=. See check-masks.py.
            if verdict == Verdict::Clippy && limit != p.value && p.mask != 0 {
                !result
            } else {
                result
            }
        },
    };
    Some(Candidate {
        lint: &LINT,
        range,
        message: if outcome {
            "this comparison is always true"
        } else {
            "this comparison is always false"
        },
    })
}

#[cfg(test)]
#[path = "tests/bad_bit_mask.rs"]
mod tests;
