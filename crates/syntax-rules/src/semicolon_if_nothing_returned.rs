//! Multiline blocks with a unit-valued expression in tail position.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::semicolon_if_nothing_returned",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Tail {
    pub range: ra_ap_syntax::TextRange,
    expression: ra_ap_syntax::TextRange,
}

impl Tail {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let block = ast::BlockExpr::cast(node.clone())?;
        let statements = block.stmt_list()?;
        let tail = statements.tail_expr()?;
        let last = tail.syntax().last_token()?;
        if matches!(last.text(), "}" | ";") || !statements.syntax().text().contains_char('\n') {
            return None;
        }
        Some(Self {
            range: super::item_span(tail.syntax())?,
            expression: tail.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: Span {
                start: self.expression.start().into(),
                end: self.expression.end().into(),
            },
            want: Want::Unit,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let Ask { span, want } = self.question();
        matches!(facts.answer(span, want), Some(Answer::Holds(true))).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "consider adding a `;` to the last statement for consistent formatting",
        })
    }
}

#[cfg(test)]
#[path = "tests/semicolon_if_nothing_returned.rs"]
mod tests;
