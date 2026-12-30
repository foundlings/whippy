use crate::cast_lossless::Cast;
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Constant, Facts, Type};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_cast",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(cast: &Cast, facts: &Facts) -> Option<Candidate> {
    if cast.has_macro_tokens() {
        return None;
    }
    if let Some(question) = cast.raw_pointer_question() {
        return matches!(
            facts.answer(question.span, question.want),
            Some(Answer::Holds(true))
        )
        .then_some(Candidate {
            lint: &LINT,
            range: cast.same_type_range(),
            message: "casting raw pointers to the same type and constness is unnecessary",
        });
    }
    let target = cast.target_primitive()?;
    let [source, expression] = cast.asks();
    let source = facts.type_of(source.span)?;
    let output = facts.type_of(expression.span)?;
    if let (Type::Integer(_), Type::Float(float)) = (source, output) {
        if target != float.as_str() {
            return None;
        }
        let question = cast.integer_to_float_literal_question()?;
        let Some(Answer::Constant(Constant::Integer(value))) =
            facts.answer(question.span, question.want)
        else {
            return None;
        };
        let bits = u128::BITS.checked_sub(value.unsigned_abs().leading_zeros())?;
        let mantissa = match float.as_str() {
            "f32" => 23,
            "f64" => 52,
            _ => return None,
        };
        return (bits != 0 && bits <= mantissa).then_some(Candidate {
            lint: &LINT,
            range: cast.range,
            message: "casting an exactly representable integer literal to a float is unnecessary",
        });
    }
    if !cast.is_same_type_source_safe(facts) {
        return None;
    }
    let name = match (source, output) {
        (Type::Integer(left), Type::Integer(right)) if left == right => left,
        (Type::Float(left), Type::Float(right)) if left == right => left,
        _ => return None,
    };
    let message = if cast.is_method_float_cast() {
        match target {
            "f32" => "casting to the same type is unnecessary (`f32` -> `f32`)",
            "f64" => "casting to the same type is unnecessary (`f64` -> `f64`)",
            _ => return None,
        }
    } else {
        "casting to the same type is unnecessary"
    };
    (name == target).then_some(Candidate {
        lint: &LINT,
        range: cast.same_type_range(),
        message,
    })
}

#[cfg(test)]
#[path = "tests/unnecessary_cast.rs"]
mod tests;
