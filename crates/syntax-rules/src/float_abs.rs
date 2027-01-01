use crate::{
    assignment_sequence::const_context,
    msrv::{self, Msrv},
    tail_position::unparenthesized,
};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, BinaryOp},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, Want};

pub struct Site {
    pub range: TextRange,
    expression: Span,
    requirement: Requirement,
    negated: bool,
    pub replacement: String,
}

enum Requirement {
    Runtime,
    Const(Msrv),
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !ast::IfExpr::can_cast(node.kind()) {
            return None;
        }
        let branch = ast::IfExpr::cast(node.clone())?;
        let condition = unparenthesized(branch.condition()?)?;
        let ast::Expr::BinExpr(comparison) = condition else {
            return None;
        };
        let (tested, zero_side, condition_positive) = match comparison.op_kind()? {
            BinaryOp::CmpOp(ast::CmpOp::Ord { ordering, .. }) => {
                let left = comparison.lhs()?;
                let right = comparison.rhs()?;
                let left_zero = is_zero_spelling(&left);
                let right_zero = is_zero_spelling(&right);
                match (left_zero, right_zero, ordering) {
                    (false, true, ast::Ordering::Greater) => (left, right, true),
                    (false, true, ast::Ordering::Less) => (left, right, false),
                    (true, false, ast::Ordering::Less) => (right, left, true),
                    (true, false, ast::Ordering::Greater) => (right, left, false),
                    _ => return None,
                }
            },
            _ => return None,
        };
        if !is_zero_spelling(&zero_side) {
            return None;
        }
        let then = branch.then_branch()?;
        let ast::ElseBranch::Block(otherwise) = branch.else_branch()? else {
            return None;
        };
        let then = branch_value(then)?;
        let otherwise = branch_value(otherwise)?;
        match &tested {
            ast::Expr::PathExpr(path) => {
                path.path()?.as_single_name_ref()?;
            },
            ast::Expr::FieldExpr(field) => {
                let ast::Expr::PathExpr(base) = field.expr()? else {
                    return None;
                };
                base.path()?.as_single_name_ref()?;
            },
            _ => return None,
        }
        let positive_branch =
            if then.syntax().text() == tested.syntax().text() && is_negation(&then, &otherwise) {
                true
            } else if otherwise.syntax().text() == tested.syntax().text()
                && is_negation(&otherwise, &then)
            {
                false
            } else {
                return None;
            };
        let negated = positive_branch != condition_positive;
        let replacement = format!(
            "{}{}.abs()",
            if negated { "-" } else { "" },
            tested.syntax().text()
        );
        let range = node.text_range();
        let inner = tested.syntax().text_range();
        let requirement = if const_context(node) {
            Requirement::Const(msrv::inherited(node)?)
        } else {
            Requirement::Runtime
        };
        Some(Self {
            range,
            expression: Span {
                start: inner.start().into(),
                end: inner.end().into(),
            },
            requirement,
            negated,
            replacement,
        })
    }

    #[must_use]
    pub fn available(&self, configured: Option<&str>, manifest: Option<(u64, u64)>) -> bool {
        match self.requirement {
            Requirement::Runtime => true,
            Requirement::Const(Msrv::Explicit(major, minor)) => (major, minor) >= (1, 85),
            Requirement::Const(Msrv::Unspecified) => match configured {
                Some(configured) => {
                    msrv::parse(configured).is_some_and(|version| version >= (1, 85))
                },
                None => manifest.is_none_or(|version| version >= (1, 85)),
            },
        }
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: self.expression,
            want: Want::FloatAbs,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        facts
            .holds(self.expression, Want::FloatAbs)
            .then_some(Candidate {
                lint: &crate::float_powf::LINT,
                range: self.range,
                message: if self.negated {
                    "manual implementation of negation of `abs` method"
                } else {
                    "manual implementation of `abs` method"
                },
            })
    }
}

fn branch_value(block: ast::BlockExpr) -> Option<ast::Expr> {
    let list = block.stmt_list()?;
    if list.statements().next().is_some() {
        return None;
    }
    unparenthesized(list.tail_expr()?)
}

fn is_negation(positive: &ast::Expr, negative: &ast::Expr) -> bool {
    let Some(ast::Expr::PrefixExpr(prefix)) = unparenthesized(negative.clone()) else {
        return false;
    };
    prefix.op_kind() == Some(ast::UnaryOp::Neg)
        && prefix
            .expr()
            .and_then(unparenthesized)
            .is_some_and(|value| value.syntax().text() == positive.syntax().text())
}

fn is_zero_spelling(expression: &ast::Expr) -> bool {
    let ast::Expr::Literal(_) = expression else {
        return false;
    };
    let text = expression.syntax().text().to_string();
    let text = text.trim().trim_matches('(').trim_matches(')');
    let numeric = text
        .strip_suffix("f32")
        .or_else(|| text.strip_suffix("f64"))
        .unwrap_or(text);
    let numeric = numeric
        .strip_prefix('-')
        .or_else(|| numeric.strip_prefix('+'))
        .unwrap_or(numeric);
    let mantissa = numeric
        .split(['e', 'E'])
        .next()
        .unwrap_or(numeric)
        .replace('_', "");
    !mantissa.is_empty()
        && mantissa.contains('0')
        && mantissa
            .chars()
            .all(|character| character == '0' || character == '.')
}
