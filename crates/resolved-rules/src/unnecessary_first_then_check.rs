use crate::collection_expression::{method, option_method, option_question, Presence};
use ra_ap_syntax::{
    ast::{self, HasArgList},
    AstNode, TextRange,
};
use whippy_candidate::Candidate;
use whippy_evidence::{collection_use::CollectionUse, Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unnecessary_first_then_check",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    first: Ask,
    presence: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(call: &ast::MethodCallExpr) -> Option<Self> {
        let presence = Presence::of(call)?;
        let first = method(call.receiver()?, "first")?;
        if first.arg_list()?.args().next().is_some() {
            return None;
        }
        let start = match presence {
            Presence::Some => first.receiver()?.syntax().text_range().start(),
            Presence::None => first.name_ref()?.syntax().text_range().start(),
        };
        Some(Self {
            range: TextRange::new(start, call.syntax().text_range().end()),
            first: crate::ask(
                first.syntax().text_range(),
                Want::CollectionUse(CollectionUse::SliceFirst),
            ),
            presence: option_question(call),
        })
    }

    #[must_use]
    pub fn asks(self) -> [Ask; 2] {
        [self.first, self.presence]
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        (facts.holds(self.first.span, self.first.want) && option_method(self.presence, facts))
            .then_some(Candidate {
                range: self.range,
                lint: &LINT,
                message: "unnecessary call to `first` to test whether a slice is empty",
            })
    }
}

#[cfg(test)]
#[path = "tests/unnecessary_first_then_check.rs"]
mod tests;
