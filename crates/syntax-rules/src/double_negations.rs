//! Written adjacent unary negations that resemble a prefix decrement.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "double_negations",
    groups: &[],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let outer = ast::PrefixExpr::cast(node.clone())?;
    if outer.op_kind() != Some(ast::UnaryOp::Neg) {
        return None;
    }
    let ast::Expr::PrefixExpr(inner) = outer.expr()? else {
        return None;
    };
    if inner.op_kind() != Some(ast::UnaryOp::Neg) {
        return None;
    }
    let operand = inner.expr()?;
    if matches!(operand, ast::Expr::PrefixExpr(next) if next.op_kind() == Some(ast::UnaryOp::Neg)) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: outer.syntax().text_range(),
        message: "consecutive unary negations resemble a prefix decrement",
    })
}

#[cfg(test)]
#[path = "tests/double_negations.rs"]
mod tests;
