use crate::cast_lossless::{Cast, IntegerWidth, integer_width};
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, Type};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::cast_precision_loss",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

#[must_use]
pub fn check(cast: &Cast, facts: &Facts) -> Option<Candidate> {
    if cast.has_macro_tokens() {
        return None;
    }
    let [operand, expression] = cast.asks();
    let (_, source) = integer_width(facts.type_of(operand.span)?)?;
    let Type::Float(target) = facts.type_of(expression.span)? else {
        return None;
    };
    let mantissa = match target.as_str() {
        "f32" => 23,
        "f64" => 52,
        _ => return None,
    };
    let width = match source {
        IntegerWidth::Fixed(bits) => bits,
        // Match Clippy's portable check, including on hosts with narrower pointers.
        IntegerWidth::Pointer => 64,
    };
    (width > mantissa).then_some(Candidate {
        lint: &LINT,
        range: cast.range,
        message: "casting an integer to a float may lose precision",
    })
}
