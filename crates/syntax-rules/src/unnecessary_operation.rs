//! Report a constructor or operator statement that only evaluates its inner operands.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_operation",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let statement = ast::ExprStmt::cast(node.clone())?;
    let expression = statement.expr()?;
    if matches!(
        ast::BinExpr::cast(expression.syntax().clone()).and_then(|binary| binary.op_kind()),
        Some(ast::BinaryOp::LogicOp(_))
    ) {
        return None;
    }
    let text = expression.syntax().text().to_string();
    if !(text.contains("(")
        || text.contains("{")
        || text.contains("[")
        || text.contains("+")
        || text.contains("&"))
        || text.contains("! {")
    {
        return None;
    }
    if !expression.syntax().descendants().any(|child| {
        child.text_range() != expression.syntax().text_range()
            && (ast::CallExpr::can_cast(child.kind())
                || ast::MethodCallExpr::can_cast(child.kind()))
    }) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: statement.syntax().text_range(),
        message: "unnecessary operation",
    })
}

#[cfg(test)]
#[path = "tests/unnecessary_operation.rs"]
mod tests;
