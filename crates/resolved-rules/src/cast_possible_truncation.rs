use crate::cast_lossless::Cast;
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, Type};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::cast_possible_truncation",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn check(cast: &Cast, facts: &Facts) -> Option<Candidate> {
    let [source_ask, target_ask] = cast.asks();
    let source = facts.type_of(source_ask.span)?;
    let target = facts.type_of(target_ask.span)?;
    truncates(source, target).then_some(Candidate {
        lint: &LINT,
        range: cast.range,
        message: "casting a float may truncate the value",
    })
}

fn truncates(source: &Type, target: &Type) -> bool {
    match (source, target) {
        (Type::Float(from), Type::Integer(_)) => matches!(from.as_str(), "f32" | "f64"),
        (Type::Float(from), Type::Float(to)) => from == "f64" && to == "f32",
        _ => false,
    }
}

#[cfg(test)]
#[path = "tests/cast_possible_truncation.rs"]
mod tests;
