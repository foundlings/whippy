//! A path used as a complete statement has no observable result.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "path_statements",
    groups: &["unused"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let statement = ast::ExprStmt::cast(node.clone())?;
    let expression = statement.expr()?;
    ast::PathExpr::cast(expression.syntax().clone())?;
    statement.semicolon_token()?;
    Some(Candidate {
        lint: &LINT,
        range: expression.syntax().text_range(),
        message: "path statement with no effect",
    })
}

#[cfg(test)]
#[path = "tests/path_statements.rs"]
mod tests;
