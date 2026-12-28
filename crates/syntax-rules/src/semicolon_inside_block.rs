//! An outer semicolon discards a plain or unsafe block's written tail.
use crate::tail_position::lexical_block;
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasAttrs};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::semicolon_inside_block",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let statement = ast::ExprStmt::cast(node.clone())?;
    statement.semicolon_token()?;
    let ast::Expr::BlockExpr(block) = statement.expr()? else {
        return None;
    };
    if !lexical_block(&block) || block.attrs().next().is_some() {
        return None;
    }
    block.stmt_list()?.tail_expr()?;
    Some(Candidate {
        lint: &LINT,
        range: block.syntax().text_range(),
        message: "consider moving the `;` inside the block for consistent formatting",
    })
}

#[cfg(test)]
#[path = "tests/semicolon_inside_block.rs"]
mod tests;
