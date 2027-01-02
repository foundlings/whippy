//! Signed integer and floating-point remainder operations with potentially different signs.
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

#[derive(Clone, Copy)]
enum Signs {
    Same,
    Different,
    Runtime,
}

impl Signs {
    fn of<T: Copy + PartialOrd + From<i8>>(left: T, right: T) -> Self {
        if (left < T::from(0)) == (right < T::from(0)) {
            Self::Same
        } else {
            Self::Different
        }
    }
}

pub struct Site {
    pub range: TextRange,
    left_range: TextRange,
    right_range: TextRange,
    left: Option<Value>,
    right: Option<Value>,
    comparison_operand: Option<Value>,
    decimal_signs: Result<(Signs, Signs), std::num::ParseFloatError>,
}

#[cfg(test)]
#[path = "tests/modulo_arithmetic.rs"]
mod tests;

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
            decimal_signs: Decimal::signs(lhs, rhs),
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
        if let whippy_evidence::Type::Float(width) = left {
            if matches!(width.as_str(), "f16" | "f128") {
                // Do not infer signs by rounding literals through f32 or f64.
                return self.candidate(Signs::Runtime);
            }
            // The literal checker reports invalid spellings. Do not infer a runtime sign for them.
            let Ok(&(single, double)) = self.decimal_signs.as_ref() else {
                return None;
            };
            return self.candidate(match width.as_str() {
                "f32" => single,
                "f64" => double,
                _ => return None,
            });
        }
        let ty = IntegerType::from_type(left)?;
        if !matches!(ty, IntegerType::Signed(_)) {
            return None;
        }
        let value = |value: &Value| value.integer(ty, facts);
        if allow_comparison_to_zero
            && self
                .comparison_operand
                .as_ref()
                .and_then(value)
                .is_some_and(Integer::zero)
        {
            return None;
        }
        let operands = self
            .left
            .as_ref()
            .and_then(value)
            .zip(self.right.as_ref().and_then(value));
        self.candidate(
            if let Some((Integer::Signed(a), Integer::Signed(b))) = operands {
                Signs::of(a, b)
            } else {
                Signs::Runtime
            },
        )
    }

    fn candidate(&self, signs: Signs) -> Option<Candidate> {
        let message = match signs {
            Signs::Same => return None,
            Signs::Different => "you are using modulo operator on constants with different signs",
            Signs::Runtime => {
                "you are using modulo operator on types that might have different signs"
            },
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

/// Evaluate at both widths until the worker resolves the operand type.
#[derive(Clone, Copy)]
struct Decimal {
    single: f32,
    double: f64,
}

impl Decimal {
    fn signs(lhs: &Expr, rhs: &Expr) -> Result<(Signs, Signs), std::num::ParseFloatError> {
        let Some((a, b)) = Self::read(lhs, 8)?.zip(Self::read(rhs, 8)?) else {
            return Ok((Signs::Runtime, Signs::Runtime));
        };
        Ok((Signs::of(a.single, b.single), Signs::of(a.double, b.double)))
    }

    fn read(expr: &Expr, depth: u8) -> Result<Option<Self>, std::num::ParseFloatError> {
        let Some(next) = depth.checked_sub(1) else {
            return Ok(None);
        };
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only decimal literals, signs and sums are evaluated"
        )]
        match expr {
            Expr::Literal(literal) => {
                let ast::LiteralKind::FloatNumber(number) = literal.kind() else {
                    return Ok(None);
                };
                let (digits, _) = number.split_into_parts();
                let digits = digits.replace('_', "");
                Ok(Some(Self {
                    single: digits.parse()?,
                    double: digits.parse()?,
                }))
            },
            Expr::ParenExpr(paren) => paren
                .expr()
                .map(|inner| Self::read(&inner, next))
                .transpose()
                .map(Option::flatten),
            Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Neg) => {
                let Some(inner) = prefix.expr() else {
                    return Ok(None);
                };
                Ok(Self::read(&inner, next)?.map(|v| Self {
                    single: -v.single,
                    double: -v.double,
                }))
            },
            Expr::BinExpr(bin) => {
                let Some(BinaryOp::ArithOp(op @ (ast::ArithOp::Add | ast::ArithOp::Sub))) =
                    bin.op_kind()
                else {
                    return Ok(None);
                };
                let Some((lhs, rhs)) = bin.lhs().zip(bin.rhs()) else {
                    return Ok(None);
                };
                let Some(left) = Self::read(&lhs, next)? else {
                    return Ok(None);
                };
                let Some(right) = Self::read(&rhs, next)? else {
                    return Ok(None);
                };
                Ok(Some(if op == ast::ArithOp::Add {
                    Self {
                        single: left.single + right.single,
                        double: left.double + right.double,
                    }
                } else {
                    Self {
                        single: left.single - right.single,
                        double: left.double - right.double,
                    }
                }))
            },
            _ => Ok(None),
        }
    }
}
