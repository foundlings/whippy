use ra_ap_syntax::ast::Radix;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::numeric_token::{NumericLiteral, Spelling};

static LINT: Lint<'static> = Lint {
    name: "clippy::mistyped_literal_suffixes",
    groups: &["clippy::all", "clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

#[must_use]
pub fn check(literal: &NumericLiteral<'_>) -> Option<Candidate> {
    if !literal.suffix.is_empty() {
        return None;
    }
    let mistyped = match literal.spelling {
        Spelling::Integer { radix, digits } => {
            let (value, width) = digits.rsplit_once('_')?;
            let limit = match width {
                "8" => u128::from(u8::MAX),
                "16" => u128::from(u16::MAX),
                "32" => u128::from(u32::MAX),
                "64" => u128::from(u64::MAX),
                _ => return None,
            };
            let base = match radix {
                Radix::Binary => 2_u32,
                Radix::Octal => 8,
                Radix::Decimal => 10,
                Radix::Hexadecimal => 16,
            };
            value
                .chars()
                .filter(|&digit| digit != '_')
                .try_fold(0_u128, |accumulated, digit| {
                    let digit = u128::from(digit.to_digit(base)?);
                    accumulated
                        .checked_mul(u128::from(base))?
                        .checked_add(digit)
                })?
                <= limit
        },
        Spelling::Float { exponent, .. } => {
            let (_, width) = exponent?.rsplit_once('_')?;
            matches!(width, "32" | "64")
        },
    };
    mistyped.then_some(Candidate {
        lint: &LINT,
        range: literal.range,
        message: "mistyped literal suffix",
    })
}

#[cfg(test)]
#[path = "tests/mistyped_literal_suffixes.rs"]
mod tests;
