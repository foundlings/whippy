use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::let_unit_value",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};
pub struct Site {
    pub range: TextRange,
    value: TextRange,
}
impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let local = ast::LetStmt::cast(node.clone())?;
        let value = local.initializer()?;
        if matches!(value, ast::Expr::AwaitExpr(_))
            || value.syntax().text() == "()"
            || local.ty().is_some_and(|ty| ty.syntax().text() == "()")
            || local.pat()?.syntax().text() == "()"
        {
            return None;
        }
        Some(Self {
            range: node.text_range(),
            value: value.syntax().text_range(),
        })
    }
    #[must_use]
    pub fn ask(&self) -> Ask {
        Ask {
            span: Span {
                start: self.value.start().into(),
                end: self.value.end().into(),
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
                message: "this let-binding has unit value",
            },
        )
    }
}
#[cfg(test)]
#[path = "tests/let_unit_value.rs"]
mod tests;
