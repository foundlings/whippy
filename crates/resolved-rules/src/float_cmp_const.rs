use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, FloatConstValue, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::float_cmp_const",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[derive(Clone)]
pub struct Comparison {
    pub range: TextRange,
    left: TextRange,
    right: TextRange,
    replacement: String,
}

impl Comparison {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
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
            left: left.syntax().text_range(),
            right: right.syntax().text_range(),
            replacement: format!("({left_text} - {right_text}).abs() {operator} error_margin"),
        })
    }

    #[must_use]
    pub fn asks(&self) -> [Ask; 4] {
        [
            crate::ask(self.left, Want::Type),
            crate::ask(self.right, Want::Type),
            crate::ask(self.left, Want::FloatConstValue),
            crate::ask(self.right, Want::FloatConstValue),
        ]
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, &str)> {
        let [left_type, right_type, left_value, right_value] = self.asks();
        let float = facts.type_of(left_type.span)?;
        if !matches!(float, Type::Float(name) if matches!(name.as_str(), "f32" | "f64"))
            || facts.type_of(right_type.span) != Some(float)
        {
            return None;
        }
        let left_value = facts.answer(left_value.span, left_value.want)?;
        let right_value = facts.answer(right_value.span, right_value.want)?;
        let eligible =
            |answer: &Answer| answer == &Answer::FloatConstValue(FloatConstValue::NonzeroFinite);
        let allowed = |answer: &Answer| {
            matches!(
                answer,
                Answer::FloatConstValue(FloatConstValue::Zero | FloatConstValue::Infinite)
            )
        };
        (eligible(left_value) || eligible(right_value))
            .then_some(!allowed(left_value) && !allowed(right_value))
            .filter(|report| *report)
            .map(|_| {
                (
                    Candidate {
                        lint: &LINT,
                        range: self.range,
                        message: "strict comparison of `f32` or `f64` constant",
                    },
                    self.replacement.as_str(),
                )
            })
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
