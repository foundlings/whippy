use crate::{cast_lossless::Cast, cast_possible_truncation};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, EnumCastEvidence, EnumCastTarget, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::cast_enum_truncation",
    groups: &["clippy::suspicious", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

#[derive(Clone, Copy)]
pub enum Source {
    Variant,
    Value,
}

impl Source {
    #[must_use]
    pub fn lint(self) -> &'static whippy_levels::Lint<'static> {
        match self {
            Self::Variant => &LINT,
            Self::Value => &cast_possible_truncation::LINT,
        }
    }

    #[must_use]
    pub fn question(self, cast: &Cast) -> Option<Ask> {
        if cast.has_macro_tokens()
            || (matches!(self, Self::Variant) && !cast.has_path_operand())
            || !cast.may_have_enum_operand()
        {
            return None;
        }
        let [_, expression] = cast.asks();
        Some(Ask {
            span: expression.span,
            want: match self {
                Self::Variant => Want::EnumVariantCast,
                Self::Value => Want::EnumValueCast,
            },
        })
    }

    #[must_use]
    pub fn check(self, cast: &Cast, facts: &Facts) -> Option<Candidate> {
        let question = self.question(cast)?;
        let Answer::EnumCast(EnumCastEvidence::Widths { required, target }) =
            facts.answer(question.span, question.want)?
        else {
            return None;
        };
        let portable = match target {
            EnumCastTarget::Fixed(bits) if required > bits => false,
            EnumCastTarget::PointerFromFixed if *required > 64 => false,
            EnumCastTarget::PointerFromFixed if *required > 32 => true,
            EnumCastTarget::Fixed(_) | EnumCastTarget::PointerFromFixed => return None,
        };
        let message = match (self, portable) {
            (Self::Variant, false) => "casting this enum variant will truncate the value",
            (Self::Variant, true) => {
                "casting this enum variant will truncate the value on targets with 32-bit pointers"
            },
            (Self::Value, false) => "casting this enum value may truncate the value",
            (Self::Value, true) => {
                "casting this enum value may truncate the value on targets with 32-bit pointers"
            },
        };
        Some(Candidate {
            lint: self.lint(),
            range: cast.range,
            message,
        })
    }
}

#[cfg(test)]
#[path = "tests/cast_enum_truncation.rs"]
mod tests;
