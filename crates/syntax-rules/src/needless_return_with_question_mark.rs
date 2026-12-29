//! A non-final return of a standard Result error with question mark is redundant.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, StandardItem, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_return_with_question_mark",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    ask: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let returning = ast::ReturnExpr::cast(node.clone())?;
        let ast::Expr::TryExpr(trying) = returning.expr()? else {
            return None;
        };
        let ast::Expr::CallExpr(call) = trying.expr()? else {
            return None;
        };
        let ast::Expr::PathExpr(path) = call.expr()? else {
            return None;
        };
        if path.path()?.qualifier().is_some() || path.path()?.segment()?.name_ref()?.text() != "Err"
        {
            return None;
        }
        let statement = ast::ExprStmt::cast(node.parent()?)?;
        let list = statement.syntax().parent().and_then(ast::StmtList::cast)?;
        if list.tail_expr().is_none()
            && list
                .statements()
                .last()
                .is_some_and(|last| last.syntax() == statement.syntax())
        {
            return None;
        }
        let range = returning.return_token()?.text_range();
        let call_range = path.syntax().text_range();
        Some(Self {
            range,
            ask: Ask {
                span: Span {
                    start: call_range.start().into(),
                    end: call_range.end().into(),
                },
                want: Want::StandardItem(StandardItem::ResultErr),
            },
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        self.ask
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (facts.answer(self.ask.span, self.ask.want) == Some(&Answer::Holds(true))).then_some(
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "unneeded return statement with question mark",
            },
        )
    }
}

#[cfg(test)]
#[path = "tests/needless_return_with_question_mark.rs"]
mod tests;
