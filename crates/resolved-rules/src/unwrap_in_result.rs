use crate::ask;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, ReturnContainer, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unwrap_in_result",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    expression: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let (range, expression) = if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            let name = call.name_ref()?.text();
            if !matches!(name.as_str(), "unwrap" | "expect") {
                return None;
            }
            (call.syntax().text_range(), call.syntax().text_range())
        } else if let Some(call) = ast::CallExpr::cast(node.clone()) {
            let callee = call.expr()?;
            let path = ast::PathExpr::cast(callee.syntax().clone())?.path()?;
            let name = path.segment()?.name_ref()?.text();
            if !matches!(name.as_str(), "unwrap" | "expect") {
                return None;
            }
            (call.syntax().text_range(), call.syntax().text_range())
        } else {
            return None;
        };
        Some(Self { range, expression })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        ask(self.expression, Want::UnwrapInResult)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = self.question();
        let Some(Answer::UnwrapInResult(Some(_))) = facts.answer(question.span, question.want) else {
            return None;
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "`unwrap` or `expect` used in a function that returns the same fallible container",
        })
    }
}
