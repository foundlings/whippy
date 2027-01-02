//! Report a short-circuit operand that is visibly an unconditional exit.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::diverging_sub_expression",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    ask: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let binary = ast::BinExpr::cast(node.clone())?;
        if !matches!(binary.op_kind(), Some(ast::BinaryOp::LogicOp(_))) {
            return None;
        }
        let right = binary.rhs()?;
        if !matches!(right, ast::Expr::CallExpr(_) | ast::Expr::MethodCallExpr(_)) {
            return None;
        }
        let range = right.syntax().text_range();
        Some(Self {
            range,
            ask: Ask {
                span: Span {
                    start: range.start().into(),
                    end: range.end().into(),
                },
                want: Want::DivergingCall,
            },
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        self.ask
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        matches!(
            facts.answer(self.ask.span, self.ask.want),
            Some(Answer::Holds(true))
        )
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "sub-expression diverges",
        })
    }
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let binary = ast::BinExpr::cast(node.clone())?;
    if !matches!(binary.op_kind(), Some(ast::BinaryOp::LogicOp(_))) {
        return None;
    }
    let right = binary.rhs()?;
    if let ast::Expr::BreakExpr(outer_break) = &right
        && let Some(ast::Expr::BlockExpr(value_block)) = outer_break.expr()
        && value_block.label().is_some()
        && let Some(body) = value_block.stmt_list()
    {
        let mut statements = body.statements();
        if let Some(ast::Stmt::ExprStmt(statement)) = statements.next()
            && statements.next().is_none()
            && body.tail_expr().is_none()
            && let Some(ast::Expr::BreakExpr(_)) = statement.expr()
        {
            let nested_break = statement.expr()?;
            return Some(Candidate {
                lint: &LINT,
                range: nested_break.syntax().text_range(),
                message: "sub-expression diverges",
            });
        }
    }
    let exit = if let ast::Expr::BlockExpr(block) = &right {
        let body = block.stmt_list()?;
        let mut statements = body.statements();
        if let Some(tail) = body.tail_expr() {
            if statements.next().is_some() {
                return None;
            }
            tail
        } else {
            let ast::Stmt::ExprStmt(only) = statements.next()? else {
                return None;
            };
            if statements.next().is_some() {
                return None;
            }
            only.expr()?
        }
    } else {
        right
    };
    if !matches!(
        exit,
        ast::Expr::ReturnExpr(_) | ast::Expr::ContinueExpr(_) | ast::Expr::BreakExpr(_)
    ) && !matches!(&exit, ast::Expr::MacroExpr(mac) if mac.macro_call()?.path()?.as_single_name_ref()?.text() == "panic")
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: exit.syntax().text_range(),
        message: "sub-expression diverges",
    })
}

#[cfg(test)]
#[path = "tests/diverging_sub_expression.rs"]
mod tests;
