use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::zero_ptr",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub const MESSAGE: &str = "cast of zero to a raw pointer";

use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;

#[path = "tests/zero_ptr.rs"]
#[cfg(test)]
mod tests;

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let cast = ast::CastExpr::cast(node.clone())?;
    if !matches!(cast.ty()?, ast::Type::PtrType(_)) {
        return None;
    }
    let mut operand = cast.expr()?;
    while let ast::Expr::ParenExpr(paren) = operand {
        operand = paren.expr()?;
    }
    let ast::Expr::Literal(literal) = operand else {
        return None;
    };
    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
        return None;
    };
    let (_, digits, suffix) = number.split_into_parts();
    if !digits.bytes().any(|digit| digit == b'0')
        || !digits.bytes().all(|digit| matches!(digit, b'0' | b'_'))
        || !matches!(
            suffix,
            "" | "i8"
                | "i16"
                | "i32"
                | "i64"
                | "i128"
                | "isize"
                | "u8"
                | "u16"
                | "u32"
                | "u64"
                | "u128"
                | "usize"
        )
        || (!crate::msrv::supports_at(node, (1, 24)) && crate::constant_context::contains(node))
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: crate::item_span(node)?,
        message: MESSAGE,
    })
}
