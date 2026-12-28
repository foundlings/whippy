use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::numeric_token::{NumericLiteral, Spelling};

static LINT: Lint<'static> = Lint {
    name: "clippy::separated_literal_suffix",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(literal: &NumericLiteral<'_>) -> Option<Candidate> {
    if !literal.has_type_suffix() || !literal.before_suffix().ends_with('_') {
        return None;
    }
    let message = match literal.spelling {
        Spelling::Integer { .. } => "integer type suffix should not be separated by an underscore",
        Spelling::Float { .. } => "float type suffix should not be separated by an underscore",
    };
    Some(Candidate {
        lint: &LINT,
        range: literal.range,
        message,
    })
}

#[cfg(test)]
#[path = "tests/separated_literal_suffix.rs"]
mod tests;
