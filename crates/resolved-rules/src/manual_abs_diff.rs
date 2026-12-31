use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, ArithOp, BinaryOp, CmpOp, Expr, Ordering},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Origin, Type, Want};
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
    cast_type: Option<String>,
}

impl Site {
    #[must_use]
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
        if !same_operand(&high_expr.0, high)
            || !same_operand(&high_expr.1, low)
            || !same_operand(&low_expr.0, low)
            || !same_operand(&low_expr.1, high)
            || high_expr.2 != low_expr.2
        {
            return None;
        }
        Some(Self {
            range: location(branch.syntax()),
            cast_type: high_expr.2,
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

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        self.operands
            .iter()
            .map(|range| crate::ask(*range, Want::Type))
            .collect()
    }
    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let first = crate::operator_value::bare_type(
            facts.type_of(crate::ask(*self.operands.first()?, Want::Type).span)?,
        );
        if !matches!(first, Type::Integer(_))
            && !is_duration(first)
        {
            return None;
        }
        if self.operands.iter().any(|range| {
            facts
                .type_of(crate::ask(*range, Want::Type).span)
                .is_none_or(|ty| crate::operator_value::bare_type(ty) != first)
        }) {
            return None;
        }
        if is_duration(first) {
            if self.cast_type.is_some() {
                return None;
            }
        } else {
            let Type::Integer(name) = first else {
                return None;
            };
            match (
                name.strip_prefix('i'),
                name.strip_prefix('u'),
                &self.cast_type,
            ) {
                (Some(width), None, Some(target)) if target == &format!("u{width}") => {},
                (None, Some(_), None) => {},
                _ => return None,
            }
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "manual absolute difference pattern without using `abs_diff`",
        })
    }
}

fn is_duration(ty: &Type) -> bool {
    matches!(ty, Type::Adt { origin: Origin::Builtin, path, .. } if path == "time::Duration")
}

fn same_operand(left: &Expr, right: &Expr) -> bool {
    if same_place(left, right) {
        return true;
    }
    match (left, right) {
        (Expr::Literal(_), Expr::Literal(_)) => left.syntax().text() == right.syntax().text(),
        (Expr::BinExpr(left), Expr::BinExpr(right))
            if left.op_kind() == Some(BinaryOp::ArithOp(ArithOp::Add))
                && right.op_kind() == Some(BinaryOp::ArithOp(ArithOp::Add)) =>
        {
            let (Some(left_lhs), Some(left_rhs), Some(right_lhs), Some(right_rhs)) = (
                left.lhs().and_then(strip),
                left.rhs().and_then(strip),
                right.lhs().and_then(strip),
                right.rhs().and_then(strip),
            ) else {
                return false;
            };
            same_operand(&left_lhs, &right_lhs) && same_operand(&left_rhs, &right_rhs)
        },
        _ => false,
    }
}

fn subtraction(expr: Expr) -> Option<(Expr, Expr, Option<String>)> {
    let expr = strip(expr)?;
    let (expr, cast) = if let Expr::CastExpr(cast) = expr {
        let target = cast.ty()?.syntax().text().to_string();
        (strip(cast.expr()?)?, Some(target))
    } else {
        (expr, None)
    };
    let Expr::BinExpr(binary) = expr else {
        return None;
    };
    if binary.op_kind()? != BinaryOp::ArithOp(ArithOp::Sub) {
        return None;
    }
    Some((strip(binary.lhs()?)?, strip(binary.rhs()?)?, cast))
}

#[cfg(test)]
#[path = "tests/manual_abs_diff.rs"]
mod tests;
