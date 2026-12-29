use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unit_hash",
    groups: &["clippy::correctness", "clippy::default"],
    default: Level::Deny,
};
pub struct Site {
    pub range: TextRange,
    receiver: TextRange,
}
impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if call.name_ref()?.text() != "hash" {
            return None;
        }
        Some(Self {
            range: crate::code_range(node),
            receiver: call.receiver()?.syntax().text_range(),
        })
    }
    #[must_use]
    pub fn ask(&self) -> Ask {
        Ask {
            span: Span {
                start: self.receiver.start().into(),
                end: self.receiver.end().into(),
            },
            want: Want::Unit,
        }
    }
    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (facts.answer(self.ask().span, Want::Unit) == Some(&Answer::Holds(true))).then_some(
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "this call to `hash` on the unit type will do nothing",
            },
        )
    }
}
#[cfg(test)]
#[path = "tests/unit_hash.rs"]
mod tests;
