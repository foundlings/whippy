use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, FloatComparison, Want};
use whippy_levels::{Level, Lint};

use crate::ask;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::float_cmp",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    replacement: String,
    asks: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let comparison = ast::BinExpr::cast(node.clone())?;
        let operator = match comparison.op_kind()? {
            ast::BinaryOp::CmpOp(ast::CmpOp::Eq { negated: false }) => '<',
            ast::BinaryOp::CmpOp(ast::CmpOp::Eq { negated: true }) => '>',
            _ => return None,
        };
        if comparison
            .syntax()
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
        let left = comparison.lhs()?;
        let right = comparison.rhs()?;
        let left_text = subtract_operand(&left)?;
        let right_text = right.syntax().text().to_string();
        let range = comparison.syntax().text_range();
        Some(Self {
            range,
            replacement: format!("({left_text} - {right_text}).abs() {operator} error_margin"),
            asks: ask(range, Want::FloatComparison),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        self.asks
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, Option<&str>)> {
        let answer = facts.answer(self.asks.span, self.asks.want)?;
        let (message, replacement) = match answer {
            Answer::FloatComparison(FloatComparison::Scalar) => (
                "strict comparison of `f32` or `f64`",
                Some(self.replacement.as_str()),
            ),
            Answer::FloatComparison(FloatComparison::Array) => {
                ("strict comparison of `f32` or `f64` arrays", None)
            },
            Answer::FloatComparison(FloatComparison::Excluded) => return None,
            _ => return None,
        };
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message,
            },
            replacement,
        ))
    }
}

fn subtract_operand(expression: &ast::Expr) -> Option<String> {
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
#[path = "tests/float_cmp.rs"]
mod tests;
