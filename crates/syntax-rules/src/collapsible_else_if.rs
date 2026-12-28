//! An else block containing a single written if can be flattened.
use ra_ap_syntax::{AstNode, SyntaxKind, ast, ast::HasAttrs};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::collapsible_else_if",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn check(branch: &ast::IfExpr) -> Option<Candidate> {
    let ast::ElseBranch::Block(block) = branch.else_branch()? else {
        return None;
    };
    let list = block.stmt_list()?;
    list.r_curly_token()?;
    let mut statements = list.statements();
    let tail = match (list.tail_expr(), statements.next()) {
        (Some(tail), None) => tail,
        (None, Some(ast::Stmt::ExprStmt(statement))) if statements.next().is_none() => {
            statement.expr()?
        },
        _ => return None,
    };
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
    if inner.attrs().next().is_some() || inner.then_branch().is_none() {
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
