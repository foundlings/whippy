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

pub struct TypedSite {
    pub replacement: Option<String>,
    pub range: TextRange,
    ask: Ask,
}

impl TypedSite {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let assignment = Assignment::lower(node)?;
        if !assignment.plain() || crate::assignment_binding::primitive(&assignment.target).is_some()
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
        let replacement = if let ast::Expr::IndexExpr(target) = &assignment.target {
            let (ast::Expr::IndexExpr(lhs), ast::Expr::IndexExpr(rhs)) = (&left, &right) else {
                return None;
            };
            let base = target.base()?;
            crate::assignment_syntax::local_name(&base)?;
            let index = literal_index(target)?;
            if !same_place(&base, &lhs.base()?)
                || !same_place(&base, &rhs.base()?)
                || index != literal_index(lhs)?
                || index == literal_index(rhs)?
            {
                return None;
            }
            Some(format!(
                "{} += {}",
                target.syntax().text(),
                rhs.syntax().text()
            ))
        } else {
            crate::assignment_syntax::local_name(&assignment.target)?;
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
            None
        };
        Some(Self {
            replacement,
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
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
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

fn literal_index(index: &ast::IndexExpr) -> Option<u32> {
    let expr = index.index()?;
    if !matches!(expr, ast::Expr::Literal(_)) {
        return None;
    }
    crate::assignment_syntax::index_number(&expr)
}

#[cfg(test)]
#[path = "tests/assign_op_pattern.rs"]
mod tests;
