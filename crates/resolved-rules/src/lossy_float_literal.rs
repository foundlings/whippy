use crate::float_literal::{Rounded, Spelling};
use ra_ap_syntax::TextRange;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub(crate) const LINT: Lint<'static> = Lint {
    name: "clippy::lossy_float_literal",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub(crate) fn check(spelling: &Spelling<'_>, rounded: &Rounded) -> bool {
    let Rounded::Integral(shortest) = rounded else {
        return false;
    };
    if spelling.exponent.is_some() {
        return false;
    }
    let requested =
        spelling
            .mantissa
            .split_once('.')
            .map_or(spelling.mantissa, |(whole, fraction)| {
                if fraction.bytes().all(|byte| byte == b'0') {
                    whole
                } else {
                    spelling.mantissa
                }
            });
    requested != shortest.as_str()
}

pub(crate) fn candidate(range: TextRange) -> Candidate {
    Candidate {
        lint: &LINT,
        range,
        message: "literal cannot be represented as the underlying type without loss of precision",
    }
}

#[cfg(test)]
#[path = "tests/lossy_float_literal.rs"]
mod tests;
