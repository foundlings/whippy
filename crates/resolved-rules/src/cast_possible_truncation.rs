use crate::cast_lossless::{Cast, fixed_integer};
use whippy_candidate::Candidate;
use ra_ap_syntax::TextRange;
use whippy_evidence::{Ask, Facts, TemplateCast, Type, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::cast_possible_truncation",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

#[must_use]
pub fn operand_question(cast: &Cast) -> Ask {
    let [source, _] = cast.asks();
    Ask {
        span: source.span,
        want: Want::DirectIntegerCastOperand,
    }
}

#[must_use]
pub fn check(cast: &Cast, facts: &Facts) -> Option<Candidate> {
    let [source_ask, target_ask] = cast.asks();
    let source = facts.type_of(source_ask.span)?;
    let target = facts.type_of(target_ask.span)?;
    if let Some(finding) = float_finding(cast.range, source, target) {
        return Some(finding);
    }
    let operand = operand_question(cast);
    if !facts.holds(operand.span, operand.want) {
        return None;
    }
    let message = integer_message(integer_width(source)?, integer_width(target)?)?;
    Some(Candidate {
        lint: &LINT,
        range: cast.range,
        message,
    })
}

#[must_use]
pub fn expanded(invocation: TextRange, cast: &TemplateCast) -> Option<Candidate> {
    float_finding(invocation, &cast.source, &cast.target)
}

fn float_finding(range: TextRange, source: &Type, target: &Type) -> Option<Candidate> {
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

enum IntegerWidth {
    Pointer,
    Fixed(u8),
}

fn integer_width(ty: &Type) -> Option<IntegerWidth> {
    if matches!(ty, Type::Integer(name) if matches!(name.as_str(), "isize" | "usize")) {
        Some(IntegerWidth::Pointer)
    } else {
        fixed_integer(ty).map(|(_, bits)| IntegerWidth::Fixed(bits))
    }
}

fn integer_message(source: IntegerWidth, target: IntegerWidth) -> Option<&'static str> {
    use IntegerWidth::{Fixed, Pointer};
    let generic = "casting an integer may truncate the value";
    match (source, target) {
        (Fixed(from), Fixed(to)) => (from > to).then_some(generic),
        // Clippy reports these across targets, irrespective of the host pointer width.
        (Pointer, Fixed(32)) => {
            Some("casting an integer may truncate the value on targets with 64-bit pointers")
        },
        (Pointer, Fixed(to)) => (to < 32).then_some(generic),
        (Fixed(64), Pointer) => {
            Some("casting an integer may truncate the value on targets with 32-bit pointers")
        },
        (Fixed(_), Pointer) | (Pointer, Pointer) => None,
    }
}

#[cfg(test)]
#[path = "tests/cast_possible_truncation.rs"]
mod tests;
