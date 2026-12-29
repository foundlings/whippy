use crate::cast_lossless::Cast;
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, Type};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_cast",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(cast: &Cast, facts: &Facts) -> Option<Candidate> {
    if cast.has_macro_tokens() || !cast.is_same_type_source_safe(facts) {
        return None;
    }
    let target = cast.target_primitive()?;
    let [source, expression] = cast.asks();
    let source = facts.type_of(source.span)?;
    let output = facts.type_of(expression.span)?;
    let name = match (source, output) {
        (Type::Integer(left), Type::Integer(right)) if left == right => left,
        (Type::Float(left), Type::Float(right)) if left == right => left,
        _ => return None,
    };
    (name == target).then_some(Candidate {
        lint: &LINT,
        range: cast.same_type_range(),
        message: "casting to the same type is unnecessary",
    })
}

#[cfg(test)]
#[path = "tests/unnecessary_cast.rs"]
mod tests;
