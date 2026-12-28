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
    value: TextRange,
    divisor: TextRange,
}

impl Site {
    pub fn lower(binary: &ast::BinExpr) -> Option<Self> {
        let op = match binary.op_kind()? {
            BinaryOp::CmpOp(op) => op,
            _ => return None,
        };
        let left = strip(binary.lhs()?)?;
        let right = strip(binary.rhs()?)?;
        let zero = |expr: &Expr| literal_integer(expr.clone()).is_some_and(|(n, _)| n == 0);
        let remainder = match op {
            CmpOp::Eq { .. } if zero(&right) => left,
            CmpOp::Eq { .. } if zero(&left) => right,
            CmpOp::Ord {
                ordering: ast::Ordering::Greater,
                strict: true,
            } if zero(&right) => left,
            CmpOp::Ord {
                ordering: ast::Ordering::Less,
                strict: true,
            } if zero(&left) => right,
            _ => return None,
        };
        let Expr::BinExpr(rem) = remainder.clone() else {
            return None;
        };
        if rem.op_kind()? != BinaryOp::ArithOp(ast::ArithOp::Rem) {
            return None;
        }
        let value = strip(rem.lhs()?)?;
        let divisor = strip(rem.rhs()?)?;
        if literal_integer(divisor.clone()).is_some_and(|(n, _)| n == 0) {
            return None;
        }
        Some(Self {
            range: location(binary.syntax()),
            value: value.syntax().text_range(),
            divisor: divisor.syntax().text_range(),
        })
    }

    pub fn asks(&self) -> Vec<Ask> {
        [self.value, self.divisor]
            .into_iter()
            .map(|range| crate::ask(range, Want::Type))
            .collect()
    }

    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let integer = |range| match facts.type_of(crate::ask(range, Want::Type).span)? {
            Type::Integer(name) => Some(name),
            _ => None,
        };
        let ty = integer(self.value)?;
        if !ty.starts_with('u') || integer(self.divisor)? != ty {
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
