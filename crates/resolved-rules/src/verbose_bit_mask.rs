use crate::bit_mask::{Operation, Proven, Test};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, ArithOp, BinaryOp, CmpOp, Expr},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::verbose_bit_mask",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

fn integer(expr: Expr) -> Option<u128> {
    let Expr::Literal(literal) = crate::bit_mask::strip(expr)? else {
        return None;
    };
    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
        return None;
    };
    number.value().ok()
}

/// Clippy checks written operands here, before commutation or constant folding.
#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Candidate> {
    let comparison = ast::BinExpr::cast(node.clone())?;
    let BinaryOp::CmpOp(CmpOp::Eq { negated: false }) = comparison.op_kind()? else {
        return None;
    };
    let Expr::BinExpr(binary) = crate::bit_mask::strip(comparison.lhs()?)? else {
        return None;
    };
    let BinaryOp::ArithOp(ArithOp::BitAnd) = binary.op_kind()? else {
        return None;
    };
    binary.lhs()?;
    let proof = Proven {
        operation: Operation::And,
        mask: integer(binary.rhs()?)?,
        value: integer(comparison.rhs()?)?,
        test: Test::Equal,
    };
    check(
        &proof,
        crate::code_range(&crate::ownership_site::grouped(node)),
    )
}

pub(crate) fn check(proof: &Proven, range: TextRange) -> Option<Candidate> {
    if proof.operation != Operation::And
        || !matches!(proof.test, Test::Equal)
        || proof.value != 0
        || proof.mask <= 1
        || proof.mask.leading_zeros() != proof.mask.count_zeros()
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range,
        message: "bit mask could be simplified with a call to `trailing_zeros`",
    })
}

#[cfg(test)]
#[path = "tests/verbose_bit_mask.rs"]
mod tests;
