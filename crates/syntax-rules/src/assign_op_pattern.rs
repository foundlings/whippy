//! Written assignment forms that can use a compound operator safely.
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::assign_op_pattern",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

use crate::assignment_binding::primitive;
use crate::assignment_syntax::{Assignment, commutative, same_place};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_evidence::{Answer, Ask, Facts, Span, Want};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let assignment = Assignment::lower(node)?;
    if !assignment.plain() {
        return None;
    }
    let ast::Expr::BinExpr(operation) = &assignment.value else {
        return None;
    };
    let ast::BinaryOp::ArithOp(operator) = operation.op_kind()? else {
        return None;
    };
    let (left, right) = (operation.lhs()?, operation.rhs()?);
    let target_type = primitive(&assignment.target)?;
    if !target_type.supports(operator) {
        return None;
    }
    let other = if same_place(&assignment.target, &left) {
        right
    } else if commutative(operator) && same_place(&assignment.target, &right) {
        left
    } else {
        return None;
    };
    let other_type = primitive(&other)?;
    if target_type != other_type
        || other
            .syntax()
            .descendants()
            .filter_map(ast::Expr::cast)
            .any(|part| same_place(&assignment.target, &part))
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: assignment.range,
        message: "manual implementation of an assign operation",
    })
}

#[derive(Clone, Copy)]
pub struct TypedSite {
    pub range: TextRange,
    ask: Ask,
}

impl TypedSite {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let assignment = Assignment::lower(node)?;
        if !assignment.plain()
            || crate::assignment_binding::primitive(&assignment.target).is_some()
            || crate::assignment_syntax::local_name(&assignment.target).is_none()
        {
            return None;
        }
        let ast::Expr::BinExpr(operation) = &assignment.value else {
            return None;
        };
        if operation.op_kind()? != ast::BinaryOp::ArithOp(ast::ArithOp::Add) {
            return None;
        }
        let left = operation.lhs()?;
        let right = operation.rhs()?;
        if let (ast::Expr::IndexExpr(target_index), ast::Expr::IndexExpr(left_index), ast::Expr::IndexExpr(right_index)) =
            (&assignment.target, &left, &right)
        {
            let target_base = target_index.base()?;
            let left_base = left_index.base()?;
            let target_subscript = target_index.index()?.syntax().text().to_string();
            let left_subscript = left_index.index()?.syntax().text().to_string();
            let right_subscript = right_index.index()?.syntax().text().to_string();
            if crate::assignment_syntax::local_name(&target_base).is_some()
                && crate::assignment_syntax::local_name(&left_base).is_some()
                && crate::assignment_syntax::same_place(&target_base, &left_base)
                && target_subscript == left_subscript
                && target_subscript != right_subscript
                && integer_literal(&target_subscript)
                && integer_literal(&right_subscript)
            {
                return Some(Self {
                    range: assignment.range,
                    ask: Ask {
                        span: Span { start: assignment.range.start().into(), end: assignment.range.end().into() },
                        want: Want::StandardAssignOperator,
                    },
                });
            }
        }
        if !same_place(&assignment.target, &left)
            || operation
                .syntax()
                .descendants()
                .filter_map(ast::Expr::cast)
                .filter(|part| same_place(&assignment.target, part))
                .count()
                != 1
            || right.syntax().descendants().any(|part| {
                ast::ClosureExpr::can_cast(part.kind()) || ast::MacroCall::can_cast(part.kind())
            })
        {
            return None;
        }
        Some(Self {
            range: assignment.range,
            ask: Ask {
                span: Span {
                    start: assignment.range.start().into(),
                    end: assignment.range.end().into(),
                },
                want: Want::StandardAssignOperator,
            },
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        self.ask
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        matches!(
            facts.answer(self.ask.span, self.ask.want),
            Some(Answer::Holds(true))
        )
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "manual implementation of an assign operation",
        })
    }
}

fn integer_literal(text: &str) -> bool {
    let digits = text.trim().replace('_', "");
    let digits = digits.strip_suffix("u8").or_else(|| digits.strip_suffix("u16"))
        .or_else(|| digits.strip_suffix("u32")).or_else(|| digits.strip_suffix("u64"))
        .or_else(|| digits.strip_suffix("u128")).or_else(|| digits.strip_suffix("usize"))
        .or_else(|| digits.strip_suffix("i8")).or_else(|| digits.strip_suffix("i16"))
        .or_else(|| digits.strip_suffix("i32")).or_else(|| digits.strip_suffix("i64"))
        .or_else(|| digits.strip_suffix("i128")).or_else(|| digits.strip_suffix("isize"))
        .unwrap_or(&digits);
    !digits.is_empty() && digits.chars().all(|character| character.is_ascii_digit())
}

#[cfg(test)]
#[path = "tests/assign_op_pattern.rs"]
mod tests;
