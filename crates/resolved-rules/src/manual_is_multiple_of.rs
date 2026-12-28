use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, BinaryOp, CmpOp, Expr},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Type, Want};
use whippy_levels::{Level, Lint};

use crate::operator_site::location;
use crate::operator_value::{literal_integer, strip};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_is_multiple_of",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    remainder: TextRange,
    value: TextRange,
    divisor: TextRange,
}

impl Site {
    pub fn lower(binary: &ast::BinExpr) -> Option<Self> {
        let CmpOp::Eq { .. } = (match binary.op_kind()? {
            BinaryOp::CmpOp(op) => op,
            _ => return None,
        }) else {
            return None;
        };
        let left = strip(binary.lhs()?)?;
        let right = strip(binary.rhs()?)?;
        let (remainder, _zero) = if literal_integer(right.clone()).is_some_and(|(n, _)| n == 0) {
            (left, right)
        } else if literal_integer(left.clone()).is_some_and(|(n, _)| n == 0) {
            (right, left)
        } else {
            return None;
        };
        let Expr::BinExpr(rem) = remainder.clone() else {
            return None;
        };
        if rem.op_kind()? != BinaryOp::ArithOp(ast::ArithOp::Rem) {
            return None;
        }
        let value = strip(rem.lhs()?)?;
        let divisor = strip(rem.rhs()?)?;
        if literal_integer(divisor.clone()).is_none_or(|(n, _)| n == 0) {
            return None;
        }
        Some(Self {
            range: location(binary.syntax()),
            remainder: remainder.syntax().text_range(),
            value: value.syntax().text_range(),
            divisor: divisor.syntax().text_range(),
        })
    }

    pub fn asks(&self) -> Vec<Ask> {
        [self.remainder, self.value, self.divisor]
            .into_iter()
            .map(|range| crate::ask(range, Want::Type))
            .collect()
    }

    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let integer = |range| match facts.type_of(crate::ask(range, Want::Type).span)? {
            Type::Integer(name) => Some(name),
            _ => None,
        };
        let ty = integer(self.remainder)?;
        if !ty.starts_with('u') || integer(self.value)? != ty || integer(self.divisor)? != ty {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "manual implementation of `.is_multiple_of()`",
        })
    }
}

#[cfg(test)]
#[path = "tests/manual_is_multiple_of.rs"]
mod tests;
