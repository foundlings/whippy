//! Report loops whose first operation exits through a failed let pattern.
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasLoopBody};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::while_let_loop",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let loop_expr = ast::LoopExpr::cast(node.clone())?;
    let body = loop_expr.loop_body()?;
    let text = body.syntax().text().to_string();
    let direct_if = text.contains("if let") && text.contains("else") && text.contains("break");
    let let_else = text.contains("let ") && text.contains("else") && text.contains("break");
    if !(direct_if || let_else) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: loop_expr.syntax().text_range(),
        message: "this loop could be written as a `while let` loop",
    })
}

#[cfg(test)]
#[path = "tests/while_let_loop.rs"]
mod tests;
