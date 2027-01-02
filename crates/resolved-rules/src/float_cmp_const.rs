use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, FloatComparison, FloatConstValue, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::float_cmp_const",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[derive(Clone)]
pub struct Comparison {
    pub range: TextRange,
    operands: Operands,
}

#[derive(Clone)]
enum Operands {
    Assertion,
    Binary {
        left: TextRange,
        right: TextRange,
        replacement: String,
    },
}

impl Comparison {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if let Some(call) = ast::MacroCall::cast(node.clone()) {
            let name = call.path()?.segment()?.name_ref()?;
            return matches!(&*name.text(), "assert_eq" | "assert_ne").then(|| Self {
                range: node.text_range(),
                operands: Operands::Assertion,
            });
        }
        let comparison = ast::BinExpr::cast(node.clone())?;
        if node
            .ancestors()
            .find_map(ast::Fn::cast)
            .and_then(|function| function.name())
            .is_some_and(|name| {
                let name = name.text();
                name == "eq"
                    || name == "ne"
                    || name == "is_nan"
                    || name.starts_with("eq_")
                    || name.ends_with("_eq")
            })
        {
            return None;
        }
        let operator = match comparison.op_kind()? {
            ast::BinaryOp::CmpOp(ast::CmpOp::Eq { negated: false }) => "<",
            ast::BinaryOp::CmpOp(ast::CmpOp::Eq { negated: true }) => ">",
            _ => return None,
        };
        let left = comparison.lhs()?;
        let right = comparison.rhs()?;
        if !direct_operand(&left) && !direct_operand(&right) {
            return None;
        }
        let left_text = subtraction_lhs(&left)?;
        let right_text = right.syntax().text().to_string();
        Some(Self {
            range: comparison.syntax().text_range(),
            operands: Operands::Binary {
                left: left.syntax().text_range(),
                right: right.syntax().text_range(),
                replacement: format!("({left_text} - {right_text}).abs() {operator} error_margin"),
            },
        })
    }

    #[must_use]
    pub fn asks(&self) -> impl Iterator<Item = Ask> {
        match &self.operands {
            Operands::Assertion => [
                Some(crate::ask(self.range, Want::FloatComparison)),
                None,
                None,
                None,
            ],
            Operands::Binary { left, right, .. } => [
                Some(crate::ask(*left, Want::Type)),
                Some(crate::ask(*right, Want::Type)),
                Some(crate::ask(*left, Want::FloatConstValue)),
                Some(crate::ask(*right, Want::FloatConstValue)),
            ],
        }
        .into_iter()
        .flatten()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, Option<&str>)> {
        let scalar = Candidate {
            lint: &LINT,
            range: self.range,
            message: "strict comparison of `f32` or `f64` constant",
        };
        let array = Candidate {
            lint: &LINT,
            range: self.range,
            message: "strict comparison of `f32` or `f64` constant arrays",
        };
        let Operands::Binary {
            left,
            right,
            replacement,
        } = &self.operands
        else {
            let ask = crate::ask(self.range, Want::FloatComparison);
            return match facts.answer(ask.span, ask.want)? {
                Answer::FloatComparison(FloatComparison::Scalar) => Some((scalar, None)),
                Answer::FloatComparison(FloatComparison::Array) => Some((array, None)),
                _ => None,
            };
        };
        let left = crate::ask(*left, Want::FloatConstValue);
        let right = crate::ask(*right, Want::FloatConstValue);
        let left_value = facts.answer(left.span, left.want)?;
        let right_value = facts.answer(right.span, right.want)?;
        if matches!(
            left_value,
            Answer::FloatConstValue(
                FloatConstValue::NonzeroF32Array(_) | FloatConstValue::NonzeroF64Array(_)
            )
        ) && left_value == right_value
        {
            return Some((array, None));
        }
        let float = facts.type_of(left.span)?;
        if !matches!(float, Type::Float(name) if matches!(name.as_str(), "f32" | "f64"))
            || facts.type_of(right.span) != Some(float)
        {
            return None;
        }
        let eligible =
            |answer: &Answer| answer == &Answer::FloatConstValue(FloatConstValue::NonzeroFinite);
        let allowed = |answer: &Answer| {
            matches!(
                answer,
                Answer::FloatConstValue(FloatConstValue::Zero | FloatConstValue::Infinite)
            )
        };
        ((eligible(left_value) || eligible(right_value))
            && !allowed(left_value)
            && !allowed(right_value))
        .then_some((scalar, Some(replacement.as_str())))
    }
}

fn direct_operand(expression: &ast::Expr) -> bool {
    matches!(expression, ast::Expr::PathExpr(_) | ast::Expr::Literal(_))
}

// Clippy keeps subtraction grouped but flattens a leading sum or cast.
fn subtraction_lhs(expression: &ast::Expr) -> Option<String> {
    let mut inner = expression.clone();
    while let ast::Expr::ParenExpr(paren) = inner {
        inner = paren.expr()?;
    }
    let flatten = match &inner {
        ast::Expr::CastExpr(_) => true,
        ast::Expr::BinExpr(binary) => binary.op_token()?.text() == "+",
        _ => false,
    };
    Some(
        if flatten { &inner } else { expression }
            .syntax()
            .text()
            .to_string(),
    )
}

#[cfg(test)]
#[path = "tests/float_cmp_const.rs"]
mod tests;
