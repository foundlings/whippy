use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, CmpOp, ElseBranch, Expr, Ordering},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};
use whippy_levels::{Level, Lint};

use crate::operator_site::{location, same_place};
use crate::operator_value::{Value, read_type, strip};
use crate::saturating_guard::{comparison, only_expr, peel_tails};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_clamp",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    input: TextRange,
    min: Value,
    max: Value,
}

impl Site {
    pub fn lower(branch: &ast::IfExpr) -> Option<Self> {
        if !crate::operator_site::msrv_at_least(branch.syntax(), (1, 66)) {
            return None;
        }
        let (CmpOp::Ord { ordering, .. }, left, right) = comparison(branch.condition()?)? else {
            return None;
        };
        let (input, max) = match ordering {
            Ordering::Greater => (&left, &right),
            Ordering::Less => (&right, &left),
        };
        let (then_expr, _) = only_expr(&branch.then_branch()?)?;
        if !same_written_value(&strip(then_expr)?, max) {
            return None;
        }
        let ElseBranch::IfExpr(inner) = branch.else_branch()? else {
            return None;
        };
        let (
            CmpOp::Ord {
                ordering: inner_ordering,
                ..
            },
            inner_left,
            inner_right,
        ) = comparison(inner.condition()?)?
        else {
            return None;
        };
        let (inner_input, min) = match inner_ordering {
            Ordering::Less => (&inner_left, &inner_right),
            Ordering::Greater => (&inner_right, &inner_left),
        };
        if !same_place(input, inner_input) {
            return None;
        }
        let (min_expr, _) = only_expr(&inner.then_branch()?)?;
        if !same_written_value(&strip(min_expr)?, min) {
            return None;
        }
        let ElseBranch::Block(inner_else) = inner.else_branch()? else {
            return None;
        };
        if !same_place(&peel_tails(Expr::BlockExpr(inner_else))?, input) {
            return None;
        }
        Some(Self {
            range: location(branch.syntax()),
            input: input.syntax().text_range(),
            min: Value::with_names(min)?,
            max: Value::with_names(max)?,
        })
    }

    pub fn asks(&self) -> Vec<Ask> {
        let mut asks = vec![crate::ask(self.input, whippy_evidence::Want::Type)];
        self.min.asks(&mut asks);
        self.max.asks(&mut asks);
        asks
    }

    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ty = read_type(facts, self.input)?;
        let integer = crate::operator_value::IntegerType::from_type(ty)?;
        let min = self.min.integer(integer, facts)?;
        let max = self.max.integer(integer, facts)?;
        min.compare(max)?.is_lt().then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "using a clamp pattern instead of the clamp function",
        })
    }
}

fn same_written_value(left: &Expr, right: &Expr) -> bool {
    same_place(left, right) || left.syntax().text() == right.syntax().text()
}

#[cfg(test)]
#[path = "tests/manual_clamp.rs"]
mod tests;
