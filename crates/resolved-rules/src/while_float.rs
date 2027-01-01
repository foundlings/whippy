use crate::{ask, code_range};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::while_float",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    condition: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let loop_ = ast::WhileExpr::cast(node.clone())?;
        let condition = ast::BinExpr::cast(loop_.condition()?.syntax().clone())?;
        Some(Self {
            range: code_range(condition.syntax()),
            condition: condition.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        ask(self.condition, Want::FloatLoop)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = self.question();
        facts
            .holds(question.span, question.want)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "while condition comparing floats",
            })
    }
}
