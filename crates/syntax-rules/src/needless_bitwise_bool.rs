use crate::boolean_expression::{Proof, Site, grouped, ungroup};
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{ArithOp, BinExpr, BinaryOp, Expr},
};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_bitwise_bool",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let binary = BinExpr::cast(node.clone())?;
    if !matches!(
        binary.op_kind()?,
        BinaryOp::ArithOp(ArithOp::BitAnd | ArithOp::BitOr)
    ) {
        return None;
    }
    let right = ungroup(binary.rhs()?)?;
    if !matches!(right, Expr::BinExpr(_) | Expr::PrefixExpr(_)) {
        return None;
    }
    let mut proof = Proof::default();
    proof.boolean(binary.lhs()?)?;
    proof.boolean(right)?;
    proof.finish(
        &grouped(node),
        &LINT,
        "use of bitwise operator instead of lazy operator between booleans",
    )
}

#[cfg(test)]
#[path = "tests/needless_bitwise_bool.rs"]
mod tests;
