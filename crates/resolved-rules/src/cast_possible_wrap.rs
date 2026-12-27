use crate::cast_lossless::{Cast, IntegerWidth, Signedness, integer_width};
use whippy_candidate::Candidate;
use whippy_evidence::Facts;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::cast_possible_wrap",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

#[must_use]
pub fn check(cast: &Cast, facts: &Facts) -> Option<Candidate> {
    if cast.has_macro_tokens() {
        return None;
    }
    let [operand, expression] = cast.asks();
    let (Signedness::Unsigned, source) = integer_width(facts.type_of(operand.span)?)? else {
        return None;
    };
    let (Signedness::Signed, target) = integer_width(facts.type_of(expression.span)?)? else {
        return None;
    };
    let message = wrap_message(source, target)?;
    Some(Candidate {
        lint: &LINT,
        range: cast.range,
        message,
    })
}

fn wrap_message(from: IntegerWidth, to: IntegerWidth) -> Option<&'static str> {
    use IntegerWidth::{Fixed, Pointer};

    let generic = "casting an unsigned integer to a signed integer may wrap";
    match (from, to) {
        (Fixed(from), Fixed(to)) => (from == to).then_some(generic),
        (Pointer, Pointer) => Some(generic),
        (Pointer, Fixed(bits)) | (Fixed(bits), Pointer) => match bits {
            16 => Some("casting to a signed integer may wrap on targets with 16-bit pointers"),
            32 => Some("casting to a signed integer may wrap on targets with 32-bit pointers"),
            64 => Some("casting to a signed integer may wrap on targets with 64-bit pointers"),
            _ => None,
        },
    }
}
