use std::cmp::Ordering;

use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, BinaryOp, Expr, RangeItem, RangeOp},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Constant, Facts, Want};
use whippy_levels::{Level, Lint};
use crate::{
    range_context::{Context, ask},
    range_literals::{Integer, integer, unparen},
};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::reversed_empty_ranges",
    groups: &["clippy::all", "clippy::correctness"],
    default: Level::Deny,
};

#[derive(Clone, Copy)]
enum Bound {
    Literal(Integer),
    Constant(TextRange),
}

impl Bound {
    fn lower(expression: Expr) -> Option<Self> {
        let expression = unparen(expression)?;
        if let Some(value) = integer(&expression) {
            return Some(Self::Literal(value));
        }
        constant_shape(&expression, 16).then(|| Self::Constant(expression.syntax().text_range()))
    }

    fn question(self) -> Option<Ask> {
        match self {
            Self::Literal(_) => None,
            Self::Constant(range) => Some(ask(range, Want::DirectConstant)),
        }
    }

    fn value(self, facts: &Facts) -> Option<Integer> {
        if let Self::Literal(value) = self {
            return Some(value);
        }
        let question = self.question()?;
        let Answer::Constant(Constant::Integer(value)) =
            facts.answer(question.span, question.want)?
        else {
            return None;
        };
        Some(Integer::from_magnitude(
            value.unsigned_abs(),
            value.is_negative(),
        ))
    }
}

// Avoid asking the worker about ordinary runtime bounds.
fn constant_shape(expr: &Expr, depth: u8) -> bool {
    let Some(depth) = depth.checked_sub(1) else {
        return false;
    };
    if let Expr::PathExpr(path) = expr {
        return path
            .path()
            .and_then(|path| path.segment())
            .and_then(|segment| segment.name_ref())
            .is_some_and(|name| name.text().bytes().any(|byte| byte.is_ascii_uppercase()));
    }
    if let Expr::ParenExpr(paren) = expr {
        return paren
            .expr()
            .is_some_and(|expr| constant_shape(&expr, depth));
    }
    if let Expr::BinExpr(binary) = expr {
        return matches!(binary.op_kind(), Some(BinaryOp::ArithOp(_)))
            && binary
                .lhs()
                .is_some_and(|expr| constant_shape(&expr, depth))
            && binary
                .rhs()
                .is_some_and(|expr| constant_shape(&expr, depth));
    }
    integer(expr).is_some()
}

pub struct Range {
    pub range: TextRange,
    start: Bound,
    end: Bound,
    context: Context,
    operator: RangeOp,
}

impl Range {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let range = ast::RangeExpr::cast(node.clone())?;
        let start = Bound::lower(range.start()?)?;
        let end = Bound::lower(range.end()?)?;
        let context = Context::of(node);
        let operator = range.op_kind()?;
        let site = Self {
            range: node.text_range(),
            start,
            end,
            context,
            operator,
        };
        // Avoid asking about ordinary forward indexing with literal endpoints.
        if let (Bound::Literal(start), Bound::Literal(end)) = (start, end)
            && !site.reversed(start.cmp(&end))
        {
            return None;
        }
        Some(site)
    }

    fn reversed(&self, ordering: Ordering) -> bool {
        match ordering {
            Ordering::Greater => true,
            Ordering::Equal => {
                matches!(self.context, Context::For) && matches!(self.operator, RangeOp::Exclusive)
            },
            Ordering::Less => false,
        }
    }

    pub fn asks(&self) -> impl Iterator<Item = Ask> {
        [
            self.start.question(),
            self.end.question(),
            self.context.index_question(),
        ]
        .into_iter()
        .flatten()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if !self.reversed(self.start.value(facts)?.cmp(&self.end.value(facts)?)) {
            return None;
        }
        let message = if matches!(self.context, Context::Index(_)) {
            if !self.context.is_builtin_index(facts) {
                return None;
            }
            "this range is reversed and using it to index a slice will panic at run-time"
        } else {
            "this range is empty so it will yield no values"
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message,
        })
    }
}

#[cfg(test)]
#[path = "tests/reversed_empty_ranges.rs"]
mod tests;
