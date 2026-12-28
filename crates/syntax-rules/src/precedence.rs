use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::precedence",
    groups: &["clippy::complexity", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let message = if let Some(binary) = ast::BinExpr::cast(node.clone()) {
        if !matches!(
            binary.op_kind()?,
            ast::BinaryOp::ArithOp(
                ast::ArithOp::BitAnd
                    | ast::ArithOp::BitOr
                    | ast::ArithOp::BitXor
                    | ast::ArithOp::Shl
                    | ast::ArithOp::Shr
            )
        ) || ![binary.lhs(), binary.rhs()]
            .into_iter()
            .flatten()
            .any(arithmetic)
        {
            return None;
        }
        "operator precedence might not be obvious"
    } else if method_after_typed_closure(node) {
        "precedence might not be obvious"
    } else {
        return None;
    };
    Some(Candidate {
        lint: &LINT,
        range: crate::item_span(node)?,
        message,
    })
}

fn arithmetic(expression: ast::Expr) -> bool {
    matches!(expression, ast::Expr::BinExpr(binary)
        if matches!(binary.op_kind(), Some(ast::BinaryOp::ArithOp(
            ast::ArithOp::Add | ast::ArithOp::Sub | ast::ArithOp::Mul |
            ast::ArithOp::Div | ast::ArithOp::Rem))))
}

fn method_after_typed_closure(node: &SyntaxNode) -> bool {
    let Some(call) = ast::MethodCallExpr::cast(node.clone()) else {
        return false;
    };
    let Some(ast::Expr::ClosureExpr(closure)) = call.receiver() else {
        return false;
    };
    closure.ret_type().is_some()
}

#[cfg(test)]
#[path = "tests/precedence.rs"]
mod tests;
