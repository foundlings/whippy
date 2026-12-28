//! Report a short-circuit boolean expression used as a statement.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::short_circuit_statement",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let statement = ast::ExprStmt::cast(node.clone())?;
    let binary = ast::BinExpr::cast(statement.expr()?.syntax().clone())?;
    if !matches!(binary.op_kind(), Some(ast::BinaryOp::LogicOp(_))) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: statement.syntax().text_range(),
        message: "boolean expression used as a statement",
    })
}

#[cfg(test)]
#[path = "tests/short_circuit_statement.rs"]
mod tests;
