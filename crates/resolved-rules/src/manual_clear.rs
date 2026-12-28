use crate::{ask, code_range, container_type, vector::zero};
use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::manual_clear",
    groups: &["clippy::perf", "clippy::default", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    receiver: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(call: &ast::MethodCallExpr) -> Option<Self> {
        if call.name_ref()?.text() != "truncate" {
            return None;
        }
        let arguments = call.arg_list()?.args().collect::<Vec<_>>();
        let [length] = arguments.as_slice() else {
            return None;
        };
        zero(length).then_some(Self {
            range: code_range(call.syntax()),
            receiver: call.receiver()?.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn ask(&self) -> whippy_evidence::Ask {
        ask(self.receiver, Want::Type)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        container_type::is_clearable(facts.answer(self.ask().span, Want::Type)).then_some(
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "truncating to zero length",
            },
        )
    }
}

#[cfg(test)]
#[path = "tests/manual_clear.rs"]
mod tests;
