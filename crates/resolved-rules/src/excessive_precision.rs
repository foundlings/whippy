use crate::float_literal::{Precision, Rounded, Spelling};
use ra_ap_syntax::TextRange;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub(crate) const LINT: Lint<'static> = Lint {
    name: "clippy::excessive_precision",
    groups: &["clippy::style", "clippy::default"],
    default: Level::Warn,
};

pub(crate) const DEFAULT_CONST_DIGITS: usize = 30;

pub(crate) fn check(spelling: &Spelling<'_>, rounded: &Rounded, precision: Precision) -> bool {
    let shortest = match rounded {
        Rounded::Integral(_) if spelling.exponent.is_none() => return false,
        Rounded::Integral(shortest) | Rounded::Fractional(shortest) => shortest,
    };
    spelling.digits() > precision.guaranteed_digits()
        && spelling.digits() > Spelling::new(shortest).digits()
}

pub(crate) fn candidate(range: TextRange) -> Candidate {
    Candidate {
        lint: &LINT,
        range,
        message: "float has excessive precision",
    }
}

#[cfg(test)]
#[path = "tests/excessive_precision.rs"]
mod tests;
