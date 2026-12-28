use ra_ap_syntax::{AstNode, ast};
use crate::memory_init::Site;
pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::manual_take",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};
#[must_use]
pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Site> {
    let ast::Expr::IfExpr(expr) = ast::Expr::cast(node.clone())? else {
        return None;
    };
    let condition = expr.condition()?;
    let binding = crate::vector::simple_name(&condition)?;
    let success = expr.then_branch()?.stmt_list()?;
    let ast::ElseBranch::Block(other) = expr.else_branch()? else {
        return None;
    };
    let other = other.stmt_list()?;
    if other.statements().next().is_some()
        || other.tail_expr()?.syntax().text() != "false"
        || success.tail_expr()?.syntax().text() != "true"
    {
        return None;
    }
    let mut stmts = success.statements();
    let ast::Stmt::ExprStmt(assign_stmt) = stmts.next()? else {
        return None;
    };
    if stmts.next().is_some() {
        return None;
    }
    let ast::Expr::BinExpr(assign) = assign_stmt.expr()? else {
        return None;
    };
    if assign.op_kind()? != (ast::BinaryOp::Assignment { op: None }) {
        return None;
    }
    let lhs = crate::vector::simple_name(&assign.lhs()?)?;
    if lhs.text() != binding.text() || assign.rhs()?.syntax().text() != "false" {
        return None;
    }
    let site = Site::new(
        &LINT,
        node.text_range(),
        "manual implementation of `mem::take`",
    );
    Some(site)
}

#[cfg(test)]
#[path = "tests/manual_take.rs"]
mod tests;
