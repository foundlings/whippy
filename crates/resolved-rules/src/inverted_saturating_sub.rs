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
        if !same_expression(&sub_left, expected_left)
            || !same_expression(&sub_right, expected_right)
        {
            return None;
        }
        let Expr::BinExpr(condition) = branch.condition()? else {
            return None;
        };
        let operands = [&left, &right, &sub_left, &sub_right]
            .into_iter()
            .flat_map(expression_ranges)
            .collect();
        Some(Self {
            range: condition.op_token()?.text_range(),
            operands,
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
        let Type::Integer(name) = facts.type_of(crate::ask(*self.operands.first()?, Want::Type).span)? else {
            return None;
        };
        if !name.starts_with('u')
            || self.operands.iter().any(|range| {
                !matches!(
                    facts.type_of(crate::ask(*range, Want::Type).span),
                    Some(Type::Integer(operand_name)) if operand_name == name
                )
            })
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

fn expression_ranges(expression: &Expr) -> Vec<TextRange> {
    std::iter::once(expression.syntax().text_range())
        .chain(
            expression
                .syntax()
                .descendants()
                .filter_map(Expr::cast)
                .map(|nested| nested.syntax().text_range()),
        )
        .collect()
}

fn same_expression(left: &Expr, right: &Expr) -> bool {
    let (Some(left), Some(right)) = (strip(left.clone()), strip(right.clone())) else {
        return false;
    };
    match (&left, &right) {
        (Expr::PathExpr(_), Expr::PathExpr(_)) => same_place(&left, &right),
        (Expr::BinExpr(left), Expr::BinExpr(right)) => {
            left.op_kind() == right.op_kind()
                && left
                    .lhs()
                    .zip(right.lhs())
                    .is_some_and(|(left, right)| same_expression(&left, &right))
                && left
                    .rhs()
                    .zip(right.rhs())
                    .is_some_and(|(left, right)| same_expression(&left, &right))
        },
        (Expr::Literal(left), Expr::Literal(right)) => {
            left.syntax().text() == right.syntax().text()
        },
        _ => false,
    }
}

#[cfg(test)]
#[path = "tests/inverted_saturating_sub.rs"]
mod tests;
