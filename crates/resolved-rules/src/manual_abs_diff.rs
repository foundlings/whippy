use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, ArithOp, BinaryOp, CmpOp, Expr, Ordering},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Type, Want};
use whippy_levels::{Level, Lint};

use crate::operator_site::{location, same_place};
use crate::operator_value::strip;
use crate::saturating_guard::{comparison, only_expr, peel_tails};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_abs_diff",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    operands: Vec<TextRange>,
}

impl Site {
    pub fn lower(branch: &ast::IfExpr) -> Option<Self> {
        let (CmpOp::Ord { ordering, .. }, left, right) = comparison(branch.condition()?)? else {
            return None;
        };
        let (greater, lesser) = if ordering == Ordering::Greater {
            (&left, &right)
        } else {
            (&right, &left)
        };
        let (then_expr, _) = only_expr(&branch.then_branch()?)?;
        let ast::ElseBranch::Block(other_block) = branch.else_branch()? else {
            return None;
        };
        let then_expr = strip(then_expr)?;
        let other_expr = peel_tails(Expr::BlockExpr(other_block))?;
        let (high, low) = (greater, lesser);
        let (high_expr, low_expr) = (subtraction(then_expr)?, subtraction(other_expr)?);
        if !same_place(&high_expr.0, high)
            || !same_place(&high_expr.1, low)
            || !same_place(&low_expr.0, low)
            || !same_place(&low_expr.1, high)
        {
            return None;
        }
        Some(Self {
            range: location(branch.syntax()),
            operands: vec![
                high.syntax().text_range(),
                low.syntax().text_range(),
                high_expr.0.syntax().text_range(),
                high_expr.1.syntax().text_range(),
                low_expr.0.syntax().text_range(),
                low_expr.1.syntax().text_range(),
            ],
        })
    }

    pub fn asks(&self) -> Vec<Ask> {
        self.operands
            .iter()
            .map(|range| crate::ask(*range, Want::Type))
            .collect()
    }
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let first = facts.type_of(crate::ask(*self.operands.first()?, Want::Type).span)?;
        if !matches!(first, Type::Integer(_))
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
            message: "manual absolute difference pattern without using `abs_diff`",
        })
    }
}

fn subtraction(expr: Expr) -> Option<(Expr, Expr)> {
    let Expr::BinExpr(binary) = strip(expr)? else {
        return None;
    };
    if binary.op_kind()? != BinaryOp::ArithOp(ArithOp::Sub) {
        return None;
    }
    Some((strip(binary.lhs()?)?, strip(binary.rhs()?)?))
}

#[cfg(test)]
#[path = "tests/manual_abs_diff.rs"]
mod tests;
