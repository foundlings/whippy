//! Report a short-circuit operand that is visibly an unconditional exit.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::diverging_sub_expression",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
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
