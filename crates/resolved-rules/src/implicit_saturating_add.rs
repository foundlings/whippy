use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, ArithOp, BinaryOp, CmpOp, Expr, Ordering},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};
use whippy_levels::{Level, Lint};

use crate::operator_site::location;
use crate::operator_value::{Extreme, literal_integer, strip};
use crate::saturating_guard::{Body, Guard, only_expr};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::implicit_saturating_add",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub struct Increment {
    pub(crate) range: TextRange,
    guard: Guard,
}

impl Increment {
    pub(crate) fn lower(branch: &ast::IfExpr) -> Option<Self> {
        if branch.else_branch().is_some() {
            return None;
        }
        let (expr, Body::Statement) = only_expr(&branch.then_branch()?)? else {
            return None;
        };
        let Expr::BinExpr(update) = strip(expr)? else {
            return None;
        };
        if update.op_kind()?
            != (BinaryOp::Assignment {
                op: Some(ArithOp::Add),
            })
            || literal_integer(update.rhs()?)? != (1, true)
        {
            return None;
        }
        let guard = Guard::lower(branch.condition()?, &strip(update.lhs()?)?)?;
        if !matches!(
            guard.relation,
            CmpOp::Eq { negated: true }
                | CmpOp::Ord {
                    ordering: Ordering::Less,
                    strict: true
                }
        ) {
            return None;
        }
        Some(Self {
            range: location(branch.syntax()),
            guard,
        })
    }

    pub(crate) fn asks(&self) -> Vec<Ask> {
        self.guard.asks()
    }

    pub(crate) fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ty = self.guard.integer(facts)?;
        (self.guard.bound.extreme(ty, facts) == Some(Extreme::Maximum)).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "manual saturating add detected",
        })
    }
}

#[cfg(test)]
#[path = "tests/implicit_saturating_add.rs"]
mod tests;
