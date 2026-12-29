//! Standard swap with a directly returned temporary cannot exchange stored state.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, StandardItem, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::swap_with_temporary",
    groups: &["clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    ask: Ask,
}

fn temporary(argument: &ast::Expr) -> bool {
    let ast::Expr::RefExpr(reference) = argument else {
        return false;
    };
    reference.mut_token().is_some()
        && reference
            .expr()
            .is_some_and(|inner| ast::CallExpr::can_cast(inner.syntax().kind()))
}

fn place(argument: &ast::Expr) -> bool {
    let ast::Expr::RefExpr(reference) = argument else {
        return false;
    };
    reference.mut_token().is_some()
        && reference
            .expr()
            .is_some_and(|expr| matches!(expr, ast::Expr::PathExpr(_) | ast::Expr::FieldExpr(_)))
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::CallExpr::cast(node.clone())?;
        let callee = call.expr()?;
        if !matches!(callee, ast::Expr::PathExpr(_)) {
            return None;
        }
        let mut args = call.arg_list()?.args();
        let left = args.next()?;
        let right = args.next()?;
        if args.next().is_some()
            || !((temporary(&left) && place(&right)) || (temporary(&right) && place(&left)))
        {
            return None;
        }
        let range = node.text_range();
        let called = callee.syntax().text_range();
        Some(Self {
            range,
            ask: Ask {
                span: Span {
                    start: called.start().into(),
                    end: called.end().into(),
                },
                want: Want::StandardItem(StandardItem::MemorySwap),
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
                message: "swap with a temporary value",
            },
        )
    }
}

#[cfg(test)]
#[path = "tests/swap_with_temporary.rs"]
mod tests;
