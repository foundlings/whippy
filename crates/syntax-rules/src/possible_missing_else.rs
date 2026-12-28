//! Adjacent block expressions can visually suggest an omitted `else`.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::source_between;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::possible_missing_else",
    groups: &["clippy::suspicious", "clippy::all"],
    default: Level::Warn,
};

fn followed_by(previous: &ast::IfExpr, following: &ast::Expr, source: &str) -> Option<Candidate> {
    let (start, message) = if let ast::Expr::IfExpr(next) = following {
        (
            next.if_token()?.text_range().start(),
            "this looks like an `else if` but the `else` is missing",
        )
    } else if let ast::Expr::BlockExpr(next) = following
        && matches!(next.modifier(), None | Some(ast::BlockModifier::Unsafe(_)))
    {
        (
            next.syntax().text_range().start(),
            "this looks like an `else {..}` but the `else` is missing",
        )
    } else {
        return None;
    };
    let end = previous.syntax().text_range().end();
    let between = source_between(source, end, start)?;
    (!between.contains('\n') && between.chars().all(char::is_whitespace)).then_some(Candidate {
        lint: &LINT,
        range: TextRange::new(end, start),
        message,
    })
}

pub fn check(node: &SyntaxNode, source: &str, candidates: &mut Vec<Candidate>) {
    let Some(list) = ast::StmtList::cast(node.clone()) else {
        return;
    };
    let mut previous = None;
    for statement in list.statements() {
        let ast::Stmt::ExprStmt(statement) = statement else {
            previous = None;
            continue;
        };
        let Some(expression) = statement.expr() else {
            previous = None;
            continue;
        };
        if let Some(prior) = previous.take() {
            candidates.extend(followed_by(&prior, &expression, source));
        }
        if statement.semicolon_token().is_none()
            && let ast::Expr::IfExpr(branch) = expression
        {
            previous = Some(branch);
        }
    }
    if let (Some(prior), Some(tail)) = (previous, list.tail_expr()) {
        candidates.extend(followed_by(&prior, &tail, source));
    }
}

#[cfg(test)]
#[path = "tests/possible_missing_else.rs"]
mod tests;
