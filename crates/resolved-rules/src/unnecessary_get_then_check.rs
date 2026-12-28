use crate::collection_expression::{method, one_argument, option_method, option_question, Presence};
use ra_ap_syntax::{ast, AstNode, TextRange};
use whippy_candidate::Candidate;
use whippy_evidence::{collection_use::CollectionUse, Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unnecessary_get_then_check",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    get: Ask,
    presence: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(call: &ast::MethodCallExpr) -> Option<Self> {
        Presence::of(call)?;
        let get = method(call.receiver()?, "get")?;
        one_argument(&get)?;
        Some(Self {
            range: TextRange::new(
                get.name_ref()?.syntax().text_range().start(),
                call.syntax().text_range().end(),
            ),
            get: crate::ask(
                get.syntax().text_range(),
                Want::CollectionUse(CollectionUse::MapOrSetGet),
            ),
            presence: option_question(call),
        })
    }

    #[must_use]
    pub fn asks(self) -> [Ask; 2] {
        [self.get, self.presence]
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        (facts.holds(self.get.span, self.get.want) && option_method(self.presence, facts))
            .then_some(Candidate {
                range: self.range,
                lint: &LINT,
                message: "unnecessary call to `get` to test collection membership",
            })
    }
}

#[cfg(test)]
#[path = "tests/unnecessary_get_then_check.rs"]
mod tests;
