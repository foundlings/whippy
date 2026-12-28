use crate::collection_expression::{small_integer, SmallInteger, one_argument};
use ra_ap_syntax::{ast, SyntaxNode, TextRange};
use whippy_candidate::Candidate;
use whippy_evidence::{collection_use::CollectionUse, Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::get_first",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    call: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(call: &ast::MethodCallExpr, node: &SyntaxNode) -> Option<Self> {
        (small_integer(one_argument(call)?) == Some(SmallInteger::Zero)).then_some(Self {
            range: crate::code_range(node),
            call: node.text_range(),
        })
    }

    #[must_use]
    pub fn ask(self) -> Ask {
        crate::ask(
            self.call,
            Want::CollectionUse(CollectionUse::SliceOrDequeGet),
        )
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        let ask = self.ask();
        facts.holds(ask.span, ask.want).then_some(Candidate {
            range: self.range,
            lint: &LINT,
            message: "accessing the first element with `get(0)`",
        })
    }
}

#[cfg(test)]
#[path = "tests/get_first.rs"]
mod tests;
