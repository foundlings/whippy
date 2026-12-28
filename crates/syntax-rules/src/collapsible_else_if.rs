//! An else block containing a single written if can be flattened.
use ra_ap_syntax::{AstNode, SyntaxKind, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::collapsible_else_if",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

fn single_expression(list: &ast::StmtList) -> Option<ast::Expr> {
    list.r_curly_token()?;
    let mut statements = list.statements();
    match (list.tail_expr(), statements.next()) {
        (Some(tail), None) => Some(tail),
        (None, Some(ast::Stmt::ExprStmt(statement))) if statements.next().is_none() => {
            statement.expr()
        },
        _ => None,
    }
}

fn has_nested_if_with_else(block: &ast::BlockExpr) -> bool {
    block
        .stmt_list()
        .and_then(|list| single_expression(&list))
        .and_then(super::without_parens)
        .is_some_and(|expression| matches!(expression, ast::Expr::IfExpr(inner) if inner.else_branch().is_some()))
}

#[must_use]
pub fn check(branch: &ast::IfExpr) -> Option<Candidate> {
    let ast::ElseBranch::Block(block) = branch.else_branch()? else {
        return None;
    };
    let list = block.stmt_list()?;
    let tail = single_expression(&list)?;
    if list
        .syntax()
        .children_with_tokens()
        .take_while(|element| element.text_range().end() <= tail.syntax().text_range().start())
        .any(|element| {
            matches!(
                element.kind(),
                SyntaxKind::COMMENT | SyntaxKind::SEMICOLON | SyntaxKind::ERROR
            )
        })
    {
        return None;
    }
    let ast::Expr::IfExpr(inner) = super::without_parens(tail)? else {
        return None;
    };
    inner.then_branch()?;
    // Keep the two sides symmetric when both contain complete decisions.
    if inner.else_branch().is_some()
        && branch
            .then_branch()
            .as_ref()
            .is_some_and(has_nested_if_with_else)
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: block.syntax().text_range(),
        message: "this `else { if .. }` block can be collapsed",
    })
}

#[cfg(test)]
#[path = "tests/collapsible_else_if.rs"]
mod tests;
