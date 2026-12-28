//! Report a short-circuit operand that is visibly an unconditional exit.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::diverging_sub_expression",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let binary = ast::BinExpr::cast(node.clone())?;
    if !matches!(binary.op_kind(), Some(ast::BinaryOp::LogicOp(_))) {
        return None;
    }
    let right = binary.rhs()?;
    let text = right.syntax().text().to_string();
    if !(text.trim_start().starts_with("return")
        || text.trim_start().starts_with("continue")
        || text.contains("panic!"))
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: right.syntax().text_range(),
        message: "sub-expression diverges",
    })
}

#[cfg(test)]
#[path = "tests/diverging_sub_expression.rs"]
mod tests;
