use crate::cast_lossless::{Cast, IntegerWidth, integer_width};
use whippy_candidate::Candidate;
use ra_ap_syntax::TextRange;
use whippy_evidence::{Ask, CastModel, Facts, TemplateCast, Type, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::cast_possible_truncation",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

#[must_use]
pub fn operand_question(cast: &Cast, model: CastModel) -> Ask {
    let [source, _] = cast.asks();
    Ask {
        span: source.span,
        want: match model {
            CastModel::Values => Want::DirectIntegerCastOperand,
            CastModel::Clippy => Want::ClippyIntegerCastOperand,
        },
    }
}

#[must_use]
pub fn check(cast: &Cast, facts: &Facts, model: CastModel) -> Option<Candidate> {
    if !cast.is_runtime() {
        return None;
    }
    let [source_ask, target_ask] = cast.asks();
    let source = facts.type_of(source_ask.span)?;
    let target = facts.type_of(target_ask.span)?;
    if let Some(finding) = float_finding(cast.range, source, target) {
        return Some(finding);
    }
    let operand = operand_question(cast, model);
    if !facts.holds(operand.span, operand.want) {
        return None;
    }
    integer_finding(cast.range, source, target)
}

fn integer_finding(range: TextRange, source: &Type, target: &Type) -> Option<Candidate> {
    let (_, from) = integer_width(source)?;
    let (_, to) = integer_width(target)?;
    let message = integer_message(from, to)?;
    Some(Candidate {
        lint: &LINT,
        range,
        message,
    })
}

#[must_use]
pub fn expanded(invocation: TextRange, cast: &TemplateCast) -> Option<Candidate> {
    float_finding(invocation, &cast.source, &cast.target)
        .or_else(|| integer_finding(invocation, &cast.source, &cast.target))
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
