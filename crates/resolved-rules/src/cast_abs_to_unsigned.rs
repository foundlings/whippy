use crate::cast_lossless::{Cast, Signedness, fixed_integer};
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, Type};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::cast_abs_to_unsigned",
    groups: &["clippy::suspicious", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(cast: &Cast, facts: &Facts) -> Option<Candidate> {
    if !cast.is_runtime() || cast.has_macro_tokens() || !cast.is_abs_method() {
        return None;
    }
    let [source_ask, target_ask] = cast.asks();
    let Type::Integer(source) = facts.type_of(source_ask.span)? else {
        return None;
    };
    let Type::Integer(target) = facts.type_of(target_ask.span)? else {
        return None;
    };
    let (Signedness::Signed, source_width) = fixed_integer(&Type::Integer(source.clone()))? else {
        return None;
    };
    let (Signedness::Unsigned, target_width) = fixed_integer(&Type::Integer(target.clone()))?
    else {
        return None;
    };
    (source_width == target_width).then_some(Candidate {
        lint: &LINT,
        range: cast.range,
        message: "casting the result of `abs()` to an unsigned type",
    })
}

#[cfg(test)]
#[path = "tests/cast_abs_to_unsigned.rs"]
mod tests;
