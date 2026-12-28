use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, ArithOp, BinaryOp, CmpOp, Expr, Ordering},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Type, Want};
use whippy_levels::{Level, Lint};

use crate::operator_site::same_place;
use crate::operator_value::{literal_integer, strip};
use crate::saturating_guard::{Body, comparison, only_expr};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::inverted_saturating_sub",
    groups: &["clippy::all", "clippy::default", "clippy::correctness"],
    default: Level::Deny,
};

pub struct Site {
    pub range: TextRange,
    operands: Vec<TextRange>,
}

impl Site {
    #[must_use]
    pub fn lower(branch: &ast::IfExpr) -> Option<Self> {
        let (CmpOp::Ord { ordering, .. }, left, right) = comparison(branch.condition()?)? else {
            return None;
        };
        if !matches!(ordering, Ordering::Greater | Ordering::Less) {
            return None;
        }
        let (then_expr, then_body) = only_expr(&branch.then_branch()?)?;
        let ast::ElseBranch::Block(other_block) = branch.else_branch()? else {
            return None;
        };
        let (other, other_body) = only_expr(&other_block)?;
        if then_body != Body::Tail || other_body != Body::Tail {
            return None;
        }
        let (subtract_expr, reversed) =
            if literal_integer(other.clone()).is_some_and(|(value, _)| value == 0) {
                (strip(then_expr)?, true)
            } else if literal_integer(then_expr.clone()).is_some_and(|(value, _)| value == 0) {
                (strip(other)?, false)
            } else {
                return None;
            };
        let Expr::BinExpr(subtract) = subtract_expr else {
            return None;
        };
        if subtract.op_kind()? != BinaryOp::ArithOp(ArithOp::Sub) {
            return None;
        }
        let sub_left = strip(subtract.lhs()?)?;
        let sub_right = strip(subtract.rhs()?)?;
        let (expected_left, expected_right) = if ordering == Ordering::Greater {
            if reversed {
                (&right, &left)
            } else {
                (&left, &right)
            }
        } else {
            if reversed {
                (&left, &right)
            } else {
                (&right, &left)
            }
        };
        if !same_place(&sub_left, expected_left) || !same_place(&sub_right, expected_right) {
            return None;
        }
        let Expr::BinExpr(condition) = branch.condition()? else {
            return None;
        };
        Some(Self {
            range: condition.op_token()?.text_range(),
            operands: vec![
                left.syntax().text_range(),
                right.syntax().text_range(),
                sub_left.syntax().text_range(),
                sub_right.syntax().text_range(),
            ],
        })
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        self.operands
            .iter()
            .map(|range| crate::ask(*range, Want::Type))
            .collect()
    }
    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let first = facts.type_of(crate::ask(*self.operands.first()?, Want::Type).span)?;
        let Type::Integer(name) = first else {
            return None;
        };
        if !name.starts_with('u')
            || self
                .operands
                .iter()
                .any(|range| facts.type_of(crate::ask(*range, Want::Type).span) != Some(first))
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "inverted arithmetic check before subtraction",
        })
    }
}

#[cfg(test)]
#[path = "tests/inverted_saturating_sub.rs"]
mod tests;
