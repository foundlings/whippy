//! An irrefutable binding cannot make an `if let` or `while let` conditional.
use crate::pattern_sites::unparenthesized;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "irrefutable_let_patterns",
    groups: &[],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    ask: Ask,
}

impl Site {
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let condition = ast::LetExpr::cast(node.clone())?;
        let owner = node.parent()?;
        let start = if let Some(branch) = ast::IfExpr::cast(owner.clone()) {
            branch.if_token()?.text_range().start()
        } else if let Some(branch) = ast::WhileExpr::cast(owner) {
            branch.while_token()?.text_range().start()
        } else {
            return None;
        };
        let pattern = unparenthesized(condition.pat()?)?;
        Some(Self {
            range: TextRange::new(start, pattern.syntax().text_range().end()),
            ask: Ask {
                span: Span {
                    start: pattern.syntax().text_range().start().into(),
                    end: pattern.syntax().text_range().end().into(),
                },
                want: Want::IrrefutableBindingPattern,
            },
        })
    }

    pub fn question(&self) -> Ask {
        self.ask
    }
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (facts.answer(self.ask.span, self.ask.want) == Some(&whippy_evidence::Answer::Holds(true)))
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "irrefutable `if let` pattern",
            })
    }
}

#[cfg(test)]
#[path = "tests/irrefutable_let_patterns.rs"]
mod tests;
