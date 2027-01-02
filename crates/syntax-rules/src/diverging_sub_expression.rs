//! Report a short-circuit operand that is visibly an unconditional exit.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::diverging_sub_expression",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

// The driver starts a new visit at each statement. Closure bodies and
// function tails do not by themselves start an expression visit.
fn visited_from_statement(call: &SyntaxNode) -> bool {
    for parent in call.ancestors().skip(1) {
        let kind = parent.kind();
        if ast::ExprStmt::can_cast(kind) || ast::LetStmt::can_cast(kind) {
            return true;
        }
        if ast::ClosureExpr::can_cast(kind)
            || ast::StmtList::can_cast(kind)
            || ast::IfExpr::can_cast(kind)
            || ast::LoopExpr::can_cast(kind)
            || ast::WhileExpr::can_cast(kind)
            || ast::ForExpr::can_cast(kind)
        {
            return false;
        }
    }
    false
}

pub struct Site {
    pub range: TextRange,
    ask: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if let Some(ast::Expr::MacroExpr(invocation)) = ast::Expr::cast(node.clone()) {
            let call = invocation.macro_call()?;
            if call.path()?.as_single_name_ref()?.text() != "panic" {
                return None;
            }
            let arguments = ast::ArgList::cast(invocation.syntax().parent()?)?;
            let parent_call = ast::CallExpr::cast(arguments.syntax().parent()?)?;
            if parent_call.arg_list()?.syntax() != arguments.syntax()
                || !visited_from_statement(parent_call.syntax())
            {
                return None;
            }
            let range = invocation.syntax().text_range();
            return Some(Self {
                range,
                ask: Ask {
                    span: Span {
                        start: range.start().into(),
                        end: range.end().into(),
                    },
                    want: Want::Type,
                },
            });
        }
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
        let diverges = matches!(
            facts.answer(self.ask.span, self.ask.want),
            Some(Answer::Holds(true))
        ) || (self.ask.want == Want::Type
            && matches!(
                facts.answer(self.ask.span, self.ask.want),
                Some(Answer::Type(Type::Never))
            ));
        diverges.then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "sub-expression diverges",
        })
    }
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    if let Some(outer_break) = ast::BreakExpr::cast(node.clone())
        && let Some(ast::Expr::BlockExpr(value_block)) = outer_break.expr()
        && value_block.label().is_some()
        && let Some(body) = value_block.stmt_list()
    {
        let mut statements = body.statements();
        if let Some(ast::Stmt::ExprStmt(statement)) = statements.next()
            && statements.next().is_none()
            && body.tail_expr().is_none()
            && let Some(ast::Expr::BreakExpr(nested_break)) = statement.expr()
        {
            return Some(Candidate {
                lint: &LINT,
                range: nested_break.syntax().text_range(),
                message: "sub-expression diverges",
            });
        }
    }
    let binary = ast::BinExpr::cast(node.clone())?;
    if !matches!(binary.op_kind(), Some(ast::BinaryOp::LogicOp(_))) {
        return None;
    }
    let right = binary.rhs()?;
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
