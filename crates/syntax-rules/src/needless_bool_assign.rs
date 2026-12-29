//! Opposite boolean assignments in both branches can assign the condition.
use crate::{
    assignment_syntax::{Assignment, local_name, same_place},
    tail_position::unparenthesized,
};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_bool_assign",
    groups: &["clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

fn supported_target(target: &ast::Expr) -> bool {
    if let ast::Expr::PrefixExpr(prefix) = target {
        prefix.op_kind() == Some(ast::UnaryOp::Deref)
            && prefix
                .expr()
                .and_then(unparenthesized)
                .is_some_and(|operand| local_name(&operand).is_some())
    } else {
        local_name(target).is_some()
    }
}

fn branch(block: &ast::BlockExpr) -> Option<(ast::Expr, bool)> {
    let mut statements = block.stmt_list()?.statements();
    let ast::Stmt::ExprStmt(statement) = statements.next()? else {
        return None;
    };
    if statements.next().is_some() || block.stmt_list()?.tail_expr().is_some() {
        return None;
    }
    statement.semicolon_token()?;
    let assignment = Assignment::lower(statement.expr()?.syntax())?;
    if !assignment.plain() || !supported_target(&assignment.target) {
        return None;
    }
    let ast::Expr::Literal(literal) = assignment.value else {
        return None;
    };
    let ast::LiteralKind::Bool(value) = literal.kind() else {
        return None;
    };
    Some((assignment.target, value))
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let if_expr = ast::IfExpr::cast(node.clone())?;
    let ast::ElseBranch::Block(other) = if_expr.else_branch()? else {
        return None;
    };
    let left = branch(&if_expr.then_branch()?)?;
    let right = branch(&other)?;
    (same_place(&left.0, &right.0) && left.1 != right.1).then_some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "if branches assign opposite boolean literals",
    })
}

#[cfg(test)]
#[path = "tests/needless_bool_assign.rs"]
mod tests;
