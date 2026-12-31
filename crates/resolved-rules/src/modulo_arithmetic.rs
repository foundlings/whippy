//! Signed primitive remainder operations with potentially different signs.
use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, BinaryOp, CmpOp, Expr},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};

use crate::operator_value::{Integer, IntegerType, Value, read_type, strip};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::modulo_arithmetic",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    left_range: TextRange,
    right_range: TextRange,
    left: Option<Value>,
    right: Option<Value>,
    comparison_operand: Option<Value>,
}

impl Site {
    pub(crate) fn lower(binary: &ast::BinExpr, lhs: &Expr, rhs: &Expr) -> Self {
        let left_range = lhs.syntax().text_range();
        let right_range = rhs.syntax().text_range();
        Self {
            range: crate::code_range(binary.syntax()),
            left_range,
            right_range,
            left: Value::with_names(lhs),
            right: Value::with_names(rhs),
            comparison_operand: comparison_operand(binary),
        }
    }

    pub(crate) fn asks(&self) -> Vec<Ask> {
        let mut asks = vec![
            crate::ask(self.left_range, Want::Type),
            crate::ask(self.right_range, Want::Type),
        ];
        for value in [&self.left, &self.right, &self.comparison_operand]
            .into_iter()
            .flatten()
        {
            value.asks(&mut asks);
        }
        asks
    }

    pub(crate) fn check(&self, facts: &Facts, allow_comparison_to_zero: bool) -> Option<Candidate> {
        let left = read_type(facts, self.left_range)?;
        let right = read_type(facts, self.right_range)?;
        if left != right {
            return None;
        }
        let ty = IntegerType::from_type(left);
        let float_width = match left {
            whippy_evidence::Type::Float(width) if width == "f32" || width == "f64" => {
                Some(width == "f32")
            },
            _ => None,
        };
        if !ty.is_some_and(|ty| matches!(ty, IntegerType::Signed(_))) && float_width.is_none() {
            return None;
        }
        let integer_value = |value: &Value| value.integer(ty?, facts);
        let float_value = |value: &Value| value.float(float_width?);
        if allow_comparison_to_zero
            && self
                .comparison_operand
                .as_ref()
                .is_some_and(|operand| integer_value(operand).is_some_and(Integer::zero))
        {
            return None;
        }
        let operands = self
            .left
            .as_ref()
            .and_then(integer_value)
            .zip(self.right.as_ref().and_then(integer_value));
        let float_operands = self
            .left
            .as_ref()
            .and_then(float_value)
            .zip(self.right.as_ref().and_then(float_value));
        let message = if let Some((Integer::Signed(left), Integer::Signed(right))) = operands {
            if (left < 0) == (right < 0) {
                return None;
            }
            "you are using modulo operator on constants with different signs"
        } else if let Some((left, right)) = float_operands {
            if (left < 0.0) == (right < 0.0) {
                return None;
            }
            "you are using modulo operator on constants with different signs"
        } else {
            "you are using modulo operator on types that might have different signs"
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message,
        })
    }
}

fn comparison_operand(binary: &ast::BinExpr) -> Option<Value> {
    let parent = binary
        .syntax()
        .ancestors()
        .skip(1)
        .find(|node| !ast::ParenExpr::can_cast(node.kind()))?;
    let comparison = ast::BinExpr::cast(parent)?;
    if !matches!(comparison.op_kind()?, BinaryOp::CmpOp(CmpOp::Eq { .. })) {
        return None;
    }
    let left = strip(comparison.lhs()?)?;
    let right = strip(comparison.rhs()?)?;
    if left.syntax() == binary.syntax() {
        Value::local(&right)
    } else if right.syntax() == binary.syntax() {
        Value::local(&left)
    } else {
        None
    }
}
