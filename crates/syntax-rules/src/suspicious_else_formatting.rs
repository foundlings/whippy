//! A line break can separate an `else` from its branch.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::source_between;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::suspicious_else_formatting",
    groups: &["clippy::suspicious", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode, source: &str) -> Option<Candidate> {
    let expression = ast::IfExpr::cast(node.clone())?;
    let then_end = expression.then_branch()?.syntax().text_range().end();
    let otherwise = expression.else_token()?.text_range();
    let (branch, block, message) = match expression.else_branch()? {
        ast::ElseBranch::IfExpr(other) => (
            other.if_token()?.text_range(),
            false,
            "this is an `else if` but the formatting might hide it",
        ),
        ast::ElseBranch::Block(block) => (
            block.stmt_list()?.l_curly_token()?.text_range(),
            true,
            "this is an `else {..}` but the formatting might hide it",
        ),
    };
    let before = source_between(source, then_end, otherwise.start())?;
    let after = source_between(source, otherwise.end(), branch.start())?;
    if !before.chars().all(char::is_whitespace) || !after.chars().all(char::is_whitespace) {
        return None;
    }
    let after_lines = after.matches('\n').count();
    let allman_block = block && before.matches('\n').count() == 1 && after_lines == 1;
    (after_lines > 0 && !allman_block).then_some(Candidate {
        lint: &LINT,
        range: TextRange::new(then_end, branch.end()),
        message,
    })
}

#[cfg(test)]
#[path = "tests/suspicious_else_formatting.rs"]
mod tests;
