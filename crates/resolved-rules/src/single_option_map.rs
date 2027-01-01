use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::single_option_map",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    question: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let function = ast::Fn::cast(node.clone())?;
        function.ret_type()?;
        let body = ast::Expr::BlockExpr(function.body()?);
        let mut tail = body;
        loop {
            let Some(block) = ast::BlockExpr::cast(tail.syntax().clone()) else {
                break;
            };
            if block.modifier().is_some() || block.statements().next().is_some() {
                break;
            }
            let Some(inner) = block.tail_expr() else {
                break;
            };
            tail = inner;
        }
        let call = ast::MethodCallExpr::cast(tail.syntax().clone())?;
        if call.name_ref()?.text() != "map" {
            return None;
        }
        let range = function.syntax().text_range();
        Some(Self {
            range,
            question: crate::ask(range, Want::OptionParameterMap),
        })
    }

    #[must_use]
    pub const fn ask(&self) -> Ask {
        self.question
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (facts.answer(self.question.span, self.question.want) == Some(&Answer::Holds(true)))
            .then_some(Candidate {
                range: self.range,
                lint: &LINT,
                message: "`fn` that only maps over argument",
            })
    }
}

#[cfg(test)]
#[path = "tests/single_option_map.rs"]
mod tests;
