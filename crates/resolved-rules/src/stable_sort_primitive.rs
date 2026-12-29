use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasArgList},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want, collection_use::CollectionUse};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::stable_sort_primitive",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    call: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(call: &ast::MethodCallExpr) -> Option<Self> {
        if call.name_ref()?.text() != "sort" || call.arg_list()?.args().next().is_some() {
            return None;
        }
        Some(Self {
            range: crate::code_range(call.syntax()),
            call: call.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        crate::ask(
            self.call,
            Want::CollectionUse(CollectionUse::PrimitiveSliceSort),
        )
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ask = self.ask();
        facts.holds(ask.span, ask.want).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "used `sort` on a slice of primitive values",
        })
    }
}

#[cfg(test)]
#[path = "tests/stable_sort_primitive.rs"]
mod tests;
