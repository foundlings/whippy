//! Collecting a mapped standard `format!` result into a `String`.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::format_collect",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    range: TextRange,
    question: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let collect = ast::MethodCallExpr::cast(node.clone())?;
        if collect.name_ref()?.text() != "collect" || collect.arg_list()?.args().next().is_some() {
            return None;
        }
        let ast::Expr::MethodCallExpr(map) = collect.receiver()? else {
            return None;
        };
        if map.name_ref()?.text() != "map" || map.arg_list()?.args().count() != 1 {
            return None;
        }
        let closure = ast::ClosureExpr::cast(map.arg_list()?.args().next()?.syntax().clone())?;
        let body = closure.body()?;
        let value = peel_blocks(body)?;
        let ast::Expr::MacroExpr(format) = value else {
            return None;
        };
        let call = format.macro_call()?;
        let path = call.path()?;
        if path
            .segments()
            .last()?
            .name_ref()?
            .text()
            != "format"
        {
            return None;
        }
        let range = collect.syntax().text_range();
        Some(Self {
            range,
            question: crate::ask(call.syntax().text_range(), Want::FormatToString),
        })
    }

    #[must_use]
    pub const fn range(&self) -> TextRange {
        self.range
    }

    #[must_use]
    pub const fn ask(&self) -> Ask {
        self.question
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        matches!(facts.answer(self.question.span, Want::FormatToString), Some(Answer::Holds(true)))
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "use of `format!` to build up a string from an iterator",
            })
    }
}

fn peel_blocks(mut expression: ast::Expr) -> Option<ast::Expr> {
    loop {
        let ast::Expr::BlockExpr(block) = expression else {
            return Some(expression);
        };
        let list = block.stmt_list()?;
        expression = list.tail_expr()?;
    }
}

#[cfg(test)]
#[path = "tests/format_collect.rs"]
mod tests;
