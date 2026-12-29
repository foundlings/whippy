//! An empty if body with no else does not perform useful work.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_ifs",
    groups: &["clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let branch = ast::IfExpr::cast(node.clone())?;
    if branch.else_branch().is_some() {
        return None;
    }
    let statement = ast::ExprStmt::cast(node.parent()?)?;
    if statement.semicolon_token().is_some() || statement.expr()?.syntax() != node {
        return None;
    }
    let statements = ast::StmtList::cast(statement.syntax().parent()?)?;
    if statements.tail_expr().is_none()
        && statements
            .statements()
            .last()
            .is_some_and(|last| last.syntax() == statement.syntax())
    {
        return None;
    }
    let condition = branch.condition()?;
    if condition
        .syntax()
        .descendants()
        .any(|part| ast::LetExpr::can_cast(part.kind()))
    {
        return None;
    }
    let body = branch.then_branch()?;
    (body.stmt_list()?.statements().next().is_none()
        && body.stmt_list()?.tail_expr().is_none()
        && !body
            .syntax()
            .descendants_with_tokens()
            .any(|part| part.kind() == ra_ap_syntax::SyntaxKind::COMMENT))
    .then_some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "empty if branch",
    })
}

#[cfg(test)]
#[path = "tests/needless_ifs.rs"]
mod tests;
