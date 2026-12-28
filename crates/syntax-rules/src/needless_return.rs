//! A return that already reaches the end of its own body.
use crate::tail_position::{self, Boundary, Position};
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast, ast::HasAttrs};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_return",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode, edition_2024: bool) -> Option<Candidate> {
    let returning = ast::ReturnExpr::cast(node.clone())?;
    if returning.attrs().next().is_some() {
        return None;
    }
    // Receiver-dependent methods can create borrow guards. Earlier editions
    // also give tail temporaries a wider scope for explicit borrows and indices.
    if returning.expr().is_some_and(|value| {
        value.syntax().descendants().any(|child| {
            (!edition_2024 && matches!(child.kind(), SyntaxKind::REF_EXPR | SyntaxKind::INDEX_EXPR))
                || ast::MethodCallExpr::cast(child).is_some_and(|call| {
                    call.receiver().is_none_or(|receiver| {
                        !matches!(
                            receiver,
                            ast::Expr::Literal(_) | ast::Expr::MethodCallExpr(_)
                        )
                    })
                })
        })
    }) {
        return None;
    }
    let position = if returning.expr().is_some() {
        Position::Transfer
    } else {
        Position::UnitTransfer
    };
    let Boundary::Return = tail_position::boundary(node, position)? else {
        return None;
    };
    let start = returning.return_token()?.text_range().start();
    Some(Candidate {
        lint: &LINT,
        range: TextRange::new(start, node.text_range().end()),
        message: "unneeded `return` statement",
    })
}

#[cfg(test)]
#[path = "tests/needless_return.rs"]
mod tests;
