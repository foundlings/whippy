//! An empty alternative without comments carries no useful information.
use ra_ap_syntax::{AstNode, SyntaxKind, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_else",
    groups: &["clippy::style", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(branch: &ast::IfExpr) -> Option<Candidate> {
    let ast::ElseBranch::Block(block) = branch.else_branch()? else {
        return None;
    };
    let start = branch.else_token()?.text_range().start();
    let list = block.stmt_list()?;
    let end = list.r_curly_token()?.text_range().end();
    if list.statements().next().is_some()
        || list.tail_expr().is_some()
        || branch.syntax().children_with_tokens().any(|element| {
            element.text_range().start() >= start && element.kind() == SyntaxKind::COMMENT
        })
        || list.syntax().descendants_with_tokens().any(|element| {
            matches!(
                element.kind(),
                SyntaxKind::COMMENT | SyntaxKind::SEMICOLON | SyntaxKind::ATTR | SyntaxKind::ERROR
            )
        })
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: TextRange::new(start, end),
        message: "this `else` branch is empty",
    })
}

#[cfg(test)]
#[path = "tests/needless_else.rs"]
mod tests;
