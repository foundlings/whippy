use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::op_ref",
    groups: &["clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Vec<Candidate> {
    let Some(binary) = ast::BinExpr::cast(node.clone()) else {
        return Vec::new();
    };
    let (Some(left), Some(right)) = (binary.lhs(), binary.rhs()) else {
        return Vec::new();
    };
    let left_ref = ast::RefExpr::cast(left.syntax().clone()).filter(|value| {
        value.mut_token().is_none()
            && value.expr().is_some_and(|expr| matches!(expr, ast::Expr::Literal(literal) if matches!(literal.kind(), ast::LiteralKind::IntNumber(_))))
    });
    let right_ref = ast::RefExpr::cast(right.syntax().clone()).filter(|value| {
        value.mut_token().is_none()
            && value.expr().is_some_and(|expr| matches!(expr, ast::Expr::Literal(literal) if matches!(literal.kind(), ast::LiteralKind::IntNumber(_))))
    });
    if left_ref.is_some() && right_ref.is_some() {
        return vec![Candidate {
            lint: &LINT,
            range: binary.syntax().text_range(),
            message: "needlessly taken reference of both operands",
        }];
    }
    Vec::new()
}

#[derive(Clone, Copy)]
pub struct TypedSite {
    pub range: TextRange,
    ask: Ask,
}

impl TypedSite {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let binary = ast::BinExpr::cast(node.clone())?;
        if !matches!(
            binary.op_kind(),
            Some(
                ast::BinaryOp::ArithOp(
                    ast::ArithOp::Add | ast::ArithOp::Mul | ast::ArithOp::BitAnd
                )
            )
        ) {
            return None;
        }
        let left = binary.lhs()?;
        let right = binary.rhs()?;
        if ast::RefExpr::can_cast(left.syntax().kind())
            || matches!(&left, ast::Expr::MacroExpr(_))
            || left
                .syntax()
                .descendants()
                .any(|part| ast::MacroCall::can_cast(part.kind()))
        {
            return None;
        }
        let ast::Expr::RefExpr(reference) = right else {
            return None;
        };
        let Some(inner) = reference.expr() else {
            return None;
        };
        if reference.mut_token().is_some()
            || matches!(&inner, ast::Expr::MacroExpr(_))
            || inner
                .syntax()
                .descendants()
                .any(|part| ast::MacroCall::can_cast(part.kind()))
        {
            return None;
        }
        let range = binary.syntax().text_range();
        Some(Self {
            range,
            ask: Ask {
                span: Span {
                    start: range.start().into(),
                    end: range.end().into(),
                },
                want: Want::OperatorReference,
            },
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        self.ask
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        matches!(
            facts.answer(self.ask.span, self.ask.want),
            Some(Answer::Holds(true))
        )
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "taken reference of right operand",
        })
    }
}

#[path = "tests/op_ref.rs"]
#[cfg(test)]
mod tests;
