use ra_ap_syntax::{
    AstNode, AstToken,
    ast::{self},
};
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
    let cond = expr.condition()?;
    let ast::Expr::PathExpr(path) = cond.clone() else {
        return None;
    };
    let binding = path.path()?.segment()?.name_ref()?.text().to_owned();
    let then_branch = expr.then_branch()?;
    let ast::Expr::BlockExpr(then_block) = then_branch.clone() else {
        return None;
    };
    let mut stmts = then_block.stmt_list()?.statements();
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
    if lhs.text() != binding || assign.rhs()?.syntax().text().to_string().trim() != "false" {
        return None;
    }
    let Some(otherwise) = expr.else_branch() else {
        return None;
    };
    if !otherwise.syntax().text().to_string().contains("false")
        || !then_branch.syntax().text().to_string().contains("true")
    {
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
