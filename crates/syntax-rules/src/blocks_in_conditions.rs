//! Statement-bearing blocks in direct conditions need to be lifted for clarity.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint { name: "clippy::blocks_in_conditions", groups: &["clippy::default", "clippy::style"], default: Level::Warn };

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let block = ast::BlockExpr::cast(node.clone())?;
    if block.label().is_some() || block.unsafe_token().is_some() || block.stmt_list()?.statements().next().is_none() { return None; }
    let parent = node.parent()?;
    let direct = ast::IfExpr::cast(parent.clone()).is_some_and(|item| item.condition().is_some_and(|expr| expr.syntax() == node))
        || ast::WhileExpr::cast(parent.clone()).is_some_and(|item| item.condition().is_some_and(|expr| expr.syntax() == node))
        || ast::MatchExpr::cast(parent).is_some_and(|item| item.expr().is_some_and(|expr| expr.syntax() == node));
    direct.then_some(Candidate { lint: &LINT, range: node.text_range(), message: "complex block in a condition" })
}

#[cfg(test)]
#[path = "tests/blocks_in_conditions.rs"]
mod tests;
