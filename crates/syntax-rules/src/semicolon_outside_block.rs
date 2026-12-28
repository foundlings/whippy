//! A statement block already discards its final expression with an inner semicolon.
use crate::tail_position::lexical_block;
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasAttrs};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::semicolon_outside_block",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let statement = ast::ExprStmt::cast(node.clone())?;
    if statement.semicolon_token().is_some() {
        return None;
    }
    let ast::Expr::BlockExpr(block) = statement.expr()? else {
        return None;
    };
    if !lexical_block(&block) || block.attrs().next().is_some() {
        return None;
    }
    let list = block.stmt_list()?;
    if list.tail_expr().is_some() {
        return None;
    }
    let ast::Stmt::ExprStmt(last) = list.statements().last()? else {
        return None;
    };
    last.semicolon_token()?;
    Some(Candidate {
        lint: &LINT,
        range: block.syntax().text_range(),
        message: "consider moving the `;` outside the block for consistent formatting",
    })
}

#[cfg(test)]
#[path = "tests/semicolon_outside_block.rs"]
mod tests;
