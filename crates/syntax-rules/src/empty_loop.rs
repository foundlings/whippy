//! A loop containing only whitespace, comments or semicolons has no work to do.
use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode, ast,
    ast::{HasAttrs, HasLoopBody},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::empty_loop",
    groups: &["clippy::suspicious", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let expression = ast::LoopExpr::cast(node.clone())?;
    let list = expression.loop_body()?.stmt_list()?;
    if list.r_curly_token().is_none()
        || !list.syntax().children_with_tokens().all(|element| {
            element.kind().is_trivia()
                || matches!(
                    element.kind(),
                    SyntaxKind::L_CURLY | SyntaxKind::R_CURLY | SyntaxKind::SEMICOLON
                )
        })
    {
        return None;
    }
    if let Some(ast::Item::Fn(owner)) = node.ancestors().find_map(ast::Item::cast)
        && owner
            .attrs()
            .any(|attr| attr.as_simple_atom().as_deref() == Some("panic_handler"))
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: super::item_span(node)?,
        message: "empty `loop {}` wastes CPU cycles",
    })
}

#[cfg(test)]
#[path = "tests/empty_loop.rs"]
mod tests;
