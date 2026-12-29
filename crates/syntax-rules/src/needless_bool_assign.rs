//! Opposite boolean assignments in both branches can assign the condition.
use crate::assignment_syntax::{Assignment, local_name};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_bool_assign",
    groups: &["clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

fn branch(block: &ast::BlockExpr) -> Option<(String, bool)> {
    let mut statements = block.stmt_list()?.statements();
    let ast::Stmt::ExprStmt(statement) = statements.next()? else {
        return None;
    };
    if statements.next().is_some() || block.stmt_list()?.tail_expr().is_some() {
        return None;
    }
    statement.semicolon_token()?;
    let assignment = Assignment::lower(statement.expr()?.syntax())?;
    if !assignment.plain() {
        return None;
    }
    let name = local_name(&assignment.target)?;
    let ast::Expr::Literal(literal) = assignment.value else {
        return None;
    };
    let ast::LiteralKind::Bool(value) = literal.kind() else {
        return None;
    };
    Some((name, value))
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let if_expr = ast::IfExpr::cast(node.clone())?;
    let ast::ElseBranch::Block(other) = if_expr.else_branch()? else {
        return None;
    };
    let left = branch(&if_expr.then_branch()?)?;
    let right = branch(&other)?;
    (left.0 == right.0 && left.1 != right.1).then_some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "if branches assign opposite boolean literals",
    })
}

#[cfg(test)]
#[path = "tests/needless_bool_assign.rs"]
mod tests;
