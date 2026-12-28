use ra_ap_syntax::{AstNode, ast};
use crate::memory_init::Site;
pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::manual_take",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};
#[must_use]
pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Site> {
    if !crate::memory_init::supports_msrv(node, (1, 40, 0)) {
        return None;
    }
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
    let then_value = success.tail_expr()?.syntax().text().to_string();
    let else_value = other.tail_expr()?.syntax().text().to_string();
    if !matches!(then_value.as_str(), "true" | "false")
        || !matches!(else_value.as_str(), "true" | "false")
        || then_value == else_value
    {
        return None;
    }
    let (assign_block, assign_value) = match (
        success.statements().next().is_some(),
        other.statements().next().is_some(),
    ) {
        (true, false) => (success, "false"),
        (false, true) => (other, "false"),
        _ => return None,
    };
    let mut stmts = assign_block.statements();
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
    if lhs.text() != binding.text() || assign.rhs()?.syntax().text() != assign_value {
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
