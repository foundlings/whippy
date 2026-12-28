//! Blocks that only wrap a match scrutinee are unnecessary in written Rust.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint { name: "clippy::block_scrutinee", groups: &["clippy::default", "clippy::suspicious"], default: Level::Warn };

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let block = ast::BlockExpr::cast(node.clone())?;
    if block.label().is_some() || block.unsafe_token().is_some()
        || block.stmt_list()?.statements().next().is_some() || block.stmt_list()?.tail_expr().is_none() { return None; }
    let direct = node.parent().and_then(ast::MatchExpr::cast).is_some_and(|item| item.expr().is_some_and(|expr| expr.syntax() == node));
    direct.then_some(Candidate { lint: &LINT, range: node.text_range(), message: "scrutinee is wrapped in a block" })
}

#[cfg(test)]
#[path = "tests/block_scrutinee.rs"]
mod tests;
