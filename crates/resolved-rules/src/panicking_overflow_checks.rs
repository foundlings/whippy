use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{ArithOp, BinaryOp, Expr},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};

use crate::operator_site::same_place;
use crate::operator_value::{IntegerType, read_type, strip};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::panicking_overflow_checks",
    groups: &["clippy::all", "clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

pub struct Comparison {
    pub(crate) range: TextRange,
    operands: [TextRange; 3],
}

impl Comparison {
    pub(crate) fn lower(less: &Expr, greater: &Expr, range: TextRange) -> Option<Self> {
        let (bin, place, commuted) = if let Expr::BinExpr(bin) = less
            && bin.op_kind() == Some(BinaryOp::ArithOp(ArithOp::Add))
        {
            (bin, greater, true)
        } else if let Expr::BinExpr(bin) = greater
            && bin.op_kind() == Some(BinaryOp::ArithOp(ArithOp::Sub))
        {
            (bin, less, false)
        } else {
            return None;
        };
        let lhs = strip(bin.lhs()?)?;
        let rhs = strip(bin.rhs()?)?;
        if !same_place(place, &lhs) && !(commuted && same_place(place, &rhs)) {
            return None;
        }
        Some(Self {
            range,
            operands: [
                lhs.syntax().text_range(),
                rhs.syntax().text_range(),
                place.syntax().text_range(),
            ],
        })
    }

    pub(crate) fn asks(&self) -> Vec<Ask> {
        self.operands
            .into_iter()
            .map(|range| crate::ask(range, Want::Type))
            .collect()
    }

    pub(crate) fn check(&self, facts: &Facts) -> Option<Candidate> {
        let [lhs, rhs, place] = self.operands.map(|range| read_type(facts, range));
        let ty = lhs?;
        if rhs != lhs
            || place != lhs
            || !matches!(IntegerType::from_type(ty)?, IntegerType::Unsigned(_))
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "you are trying to use classic C overflow conditions that will fail in Rust",
        })
    }
}

#[cfg(test)]
#[path = "tests/panicking_overflow_checks.rs"]
mod tests;
