use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::precedence_bits",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let binary = ast::BinExpr::cast(node.clone())?;
    if !matches!(
        binary.op_kind()?,
        ast::BinaryOp::ArithOp(ast::ArithOp::BitAnd | ast::ArithOp::BitOr | ast::ArithOp::BitXor)
    ) || ![binary.lhs(), binary.rhs()]
        .into_iter()
        .flatten()
        .any(shift)
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: crate::item_span(node)?,
        message: "operator precedence might not be obvious",
    })
}

fn shift(expression: ast::Expr) -> bool {
    matches!(expression, ast::Expr::BinExpr(binary)
        if matches!(binary.op_kind(), Some(ast::BinaryOp::ArithOp(ast::ArithOp::Shl | ast::ArithOp::Shr))))
}

#[cfg(test)]
#[path = "tests/precedence_bits.rs"]
mod tests;
