use ra_ap_syntax::ast::Radix;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::numeric_token::{NumericLiteral, Spelling};

static LINT: Lint<'static> = Lint {
    name: "clippy::mixed_case_hex_literals",
    groups: &["clippy::all", "clippy::style", "clippy::default"],
    default: Level::Warn,
};

#[must_use]
pub fn check(literal: &NumericLiteral<'_>) -> Option<Candidate> {
    let Spelling::Integer {
        radix: Radix::Hexadecimal,
        digits,
    } = literal.spelling
    else {
        return None;
    };
    (digits.bytes().any(|digit| matches!(digit, b'a'..=b'f'))
        && digits.bytes().any(|digit| matches!(digit, b'A'..=b'F')))
    .then_some(Candidate {
        lint: &LINT,
        range: literal.range,
        message: "inconsistent casing in hexadecimal literal",
    })
}

#[cfg(test)]
#[path = "tests/mixed_case_hex_literals.rs"]
mod tests;
