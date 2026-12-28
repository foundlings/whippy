use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::op_ref",
    groups: &["clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

pub fn check(node: &SyntaxNode) -> Vec<Candidate> {
    let Some(binary) = ast::BinExpr::cast(node.clone()) else { return Vec::new() };
    let (Some(left), Some(right)) = (binary.lhs(), binary.rhs()) else { return Vec::new() };
    let left_ref = ast::RefExpr::cast(left.syntax().clone()).filter(|value| {
        value.mut_token().is_none()
            && value.expr().is_some_and(|expr| matches!(expr, ast::Expr::Literal(literal) if matches!(literal.kind(), ast::LiteralKind::IntNumber(_))))
    });
    let right_ref = ast::RefExpr::cast(right.syntax().clone()).filter(|value| {
        value.mut_token().is_none()
            && value.expr().is_some_and(|expr| matches!(expr, ast::Expr::Literal(literal) if matches!(literal.kind(), ast::LiteralKind::IntNumber(_))))
    });
    if left_ref.is_some() && right_ref.is_some() {
        return vec![Candidate { lint: &LINT, range: binary.syntax().text_range(), message: "needlessly taken reference of both operands" }];
    }
    if right_ref.is_some() {
        return vec![Candidate { lint: &LINT, range: binary.syntax().text_range(), message: "taken reference of right operand" }];
    }
    if left_ref.is_some() {
        return vec![Candidate { lint: &LINT, range: binary.syntax().text_range(), message: "taken reference of left operand" }];
    }
    Vec::new()
}

#[path = "tests/op_ref.rs"]
#[cfg(test)]
mod tests;
