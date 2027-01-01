use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::suspicious_xor_used_as_pow",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<(Candidate, String)> {
    let binary = ast::BinExpr::cast(node.clone())?;
    if !matches!(
        binary.op_kind(),
        Some(ast::BinaryOp::ArithOp(ast::ArithOp::BitXor))
    ) {
        return None;
    }
    let left = integer_literal(binary.lhs()?)?;
    let right = integer_literal(binary.rhs()?)?;
    if right.radix() != ast::Radix::Decimal {
        return None;
    }
    let replacement = format!(
        "{}.pow({})",
        rendered_integer(&left)?,
        rendered_integer(&right)?
    );
    Some((
        Candidate {
            lint: &LINT,
            range: crate::item_span(node)?,
            message: "`^` is not the exponentiation operator",
        },
        replacement,
    ))
}

fn integer_literal(mut expression: ast::Expr) -> Option<ast::IntNumber> {
    loop {
        match expression {
            ast::Expr::ParenExpr(paren) => expression = paren.expr()?,
            ast::Expr::Literal(literal) => {
                let ast::LiteralKind::IntNumber(number) = literal.kind() else {
                    return None;
                };
                return Some(number);
            },
            _ => return None,
        }
    }
}

fn rendered_integer(number: &ast::IntNumber) -> Option<String> {
    let value = number.value().ok()?;
    let suffix = number.suffix().unwrap_or("");
    Some(format!("{value}{suffix}"))
}

#[cfg(test)]
#[path = "tests/suspicious_xor_used_as_pow.rs"]
mod tests;
