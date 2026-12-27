use crate::cast_lossless::Cast;
use whippy_candidate::Candidate;
use ra_ap_syntax::TextRange;
use whippy_evidence::{Facts, TemplateCast, Type};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::cast_possible_truncation",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

#[must_use]
pub fn check(cast: &Cast, facts: &Facts) -> Option<Candidate> {
    let [source_ask, target_ask] = cast.asks();
    let source = facts.type_of(source_ask.span)?;
    let target = facts.type_of(target_ask.span)?;
    finding(cast.range, source, target)
}

#[must_use]
pub fn expanded(invocation: TextRange, cast: &TemplateCast) -> Option<Candidate> {
    finding(invocation, &cast.source, &cast.target)
}

fn finding(range: TextRange, source: &Type, target: &Type) -> Option<Candidate> {
    truncates(source, target).then_some(Candidate {
        lint: &LINT,
        range,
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
