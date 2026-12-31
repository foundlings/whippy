use ra_ap_syntax::{AstNode, TextRange, ast::Expr};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

use crate::operator_value::{Extreme, IntegerType, Value, read_type};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::absurd_extreme_comparisons",
    groups: &["clippy::all", "clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

pub struct Comparison {
    pub(crate) range: TextRange,
    less: Operand,
    greater: Operand,
    strict: bool,
}

struct Operand {
    range: TextRange,
    value: Option<Value>,
}

impl Comparison {
    pub(crate) fn lower(
        less: &Expr,
        greater: &Expr,
        strict: bool,
        range: TextRange,
    ) -> Option<Self> {
        if matches!(less, Expr::CastExpr(_)) || matches!(greater, Expr::CastExpr(_)) {
            return None;
        }
        let lower = |expr: &Expr| {
            Operand {
            range: expr.syntax().text_range(),
            value: Value::with_names(expr).filter(|value| match value {
                Value::Named(_) => {
                    matches!(expr, Expr::PathExpr(path) if path.path()
                        .and_then(|path| path.segment()?.name_ref())
                        .is_some_and(|name| name.text().trim_start_matches('_').starts_with(char::is_uppercase)))
                }
                Value::IntegerLiteral { magnitude, sign } => literal_extreme(*magnitude, *sign),
                Value::BuiltinBoundary { .. } => matches!(crate::operator_value::strip(expr.clone()), Some(Expr::PathExpr(_))),
                Value::FloatLiteral(_) | Value::Boolean(_) | Value::Negated(_)
                | Value::Not(_) | Value::Calculated { .. } => true,
            }),
        }
        };
        let less = lower(less);
        let greater = lower(greater);
        (less.value.is_some() || greater.value.is_some()).then_some(Self {
            range,
            less,
            greater,
            strict,
        })
    }

    fn contains_boolean(&self) -> bool {
        matches!(self.less.value, Some(Value::Boolean(_)))
            || matches!(self.greater.value, Some(Value::Boolean(_)))
    }

    pub(crate) fn asks(&self) -> Vec<Ask> {
        let want = if self.contains_boolean() {
            Want::Boolean
        } else {
            Want::Type
        };
        let mut questions = Vec::new();
        for operand in [&self.less, &self.greater] {
            questions.push(crate::ask(operand.range, want));
            if let Some(value) = &operand.value {
                value.asks(&mut questions);
            }
        }
        questions
    }

    pub(crate) fn check(&self, facts: &Facts) -> Option<Candidate> {
        let [less, greater] = if self.contains_boolean() {
            let extreme = |operand: &Operand| match &operand.value {
                Some(Value::Boolean(false)) => Some(Extreme::Minimum),
                Some(Value::Boolean(true)) => Some(Extreme::Maximum),
                _ => None,
            };
            for operand in [&self.less, &self.greater] {
                let question = crate::ask(operand.range, Want::Boolean);
                if facts.answer(question.span, question.want) != Some(&Answer::Holds(true)) {
                    return None;
                }
            }
            [extreme(&self.less), extreme(&self.greater)]
        } else {
            let ty = read_type(facts, self.less.range)?;
            if ty != read_type(facts, self.greater.range)? {
                return None;
            }
            let ty = IntegerType::from_type(ty)?;
            [
                self.less
                    .value
                    .as_ref()
                    .and_then(|value| value.extreme(ty, facts)),
                self.greater
                    .value
                    .as_ref()
                    .and_then(|value| value.extreme(ty, facts)),
            ]
        };
        let report = if self.strict {
            less == Some(Extreme::Maximum) || greater == Some(Extreme::Minimum)
        } else {
            less.is_some() || greater.is_some()
        };
        report.then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "this comparison involving the minimum or maximum element for this type contains a case that is always true or always false",
        })
    }
}

fn literal_extreme(magnitude: u128, sign: crate::operator_value::LiteralSign) -> bool {
    use crate::operator_value::LiteralSign;
    match sign {
        LiteralSign::Positive => {
            magnitude == 0
                || magnitude == u128::MAX
                || magnitude.checked_add(1).is_some_and(|next| {
                    next.is_power_of_two()
                        && matches!(
                            next.trailing_zeros(),
                            7 | 8 | 15 | 16 | 31 | 32 | 63 | 64 | 127
                        )
                })
        },
        LiteralSign::Negative => {
            magnitude.is_power_of_two()
                && matches!(magnitude.trailing_zeros(), 7 | 15 | 31 | 63 | 127)
        },
    }
}

#[cfg(test)]
#[path = "tests/absurd_extreme_comparisons.rs"]
mod tests;
