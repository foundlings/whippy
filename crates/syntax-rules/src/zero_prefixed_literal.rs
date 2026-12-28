use ra_ap_syntax::ast::Radix;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::numeric_token::{NumericLiteral, Spelling};

static LINT: Lint<'static> = Lint {
    name: "clippy::zero_prefixed_literal",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

#[must_use]
pub fn check(literal: &NumericLiteral<'_>) -> Option<Candidate> {
    let Spelling::Integer {
        radix: Radix::Decimal,
        digits,
    } = literal.spelling
    else {
        return None;
    };
    (digits.starts_with('0') && digits.bytes().any(|digit| matches!(digit, b'1'..=b'9'))).then_some(
        Candidate {
            lint: &LINT,
            range: literal.range,
            message: "this is a decimal constant",
        },
    )
}

#[cfg(test)]
#[path = "tests/zero_prefixed_literal.rs"]
mod tests;
