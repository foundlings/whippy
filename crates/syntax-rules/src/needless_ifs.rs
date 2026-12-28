//! An empty if body with no else does not perform useful work.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint { name: "clippy::needless_ifs", groups: &["clippy::default", "clippy::complexity"], default: Level::Warn };

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let branch = ast::IfExpr::cast(node.clone())?;
    if branch.else_branch().is_some() { return None; }
    let condition = branch.condition()?;
    if condition.syntax().descendants().any(|part| ast::CallExpr::can_cast(part.kind()) || ast::MethodCallExpr::can_cast(part.kind()) || ast::MacroCall::can_cast(part.kind())) { return None; }
    let body = branch.then_branch()?;
    (body.stmt_list()?.statements().next().is_none() && body.stmt_list()?.tail_expr().is_none())
        .then_some(Candidate { lint: &LINT, range: node.text_range(), message: "empty if branch" })
}

#[cfg(test)]
#[path = "tests/needless_ifs.rs"]
mod tests;
