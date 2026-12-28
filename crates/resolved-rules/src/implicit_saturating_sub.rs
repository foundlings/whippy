use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, ArithOp, BinaryOp, CmpOp, ElseBranch, Expr, Ordering},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};

use crate::operator_site::{location, same_place};
use crate::operator_value::{Extreme, IntegerType, Value, literal_integer, read_type, strip};
use crate::saturating_guard::{Guard, comparison, only_expr, peel_tails};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::implicit_saturating_sub",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub struct Subtraction {
    pub(crate) range: TextRange,
    form: Form,
}

enum Form {
    Decrement(Guard),
    Difference(Vec<TextRange>),
}

impl Subtraction {
    pub(crate) fn lower(branch: &ast::IfExpr) -> Option<Self> {
        let form = match branch.else_branch() {
            None => Form::Decrement(decrement(branch)?),
            Some(ElseBranch::Block(other)) => Form::Difference(difference(branch, other)?),
            Some(ElseBranch::IfExpr(_)) => return None,
        };
        Some(Self {
            range: location(branch.syntax()),
            form,
        })
    }

    pub(crate) fn asks(&self) -> Vec<Ask> {
        match &self.form {
            Form::Decrement(guard) => guard.asks(),
            Form::Difference(operands) => operands
                .iter()
                .map(|range| crate::ask(*range, Want::Type))
                .collect(),
        }
    }

    pub(crate) fn check(&self, facts: &Facts) -> Option<Candidate> {
        let message = match &self.form {
            Form::Decrement(guard) => {
                let ty = guard.integer(facts)?;
                let min = match (&guard.bound, ty) {
                    (
                        Value::IntegerLiteral {
                            magnitude: 0,
                            sign: crate::operator_value::LiteralSign::Positive,
                        },
                        IntegerType::Unsigned(_),
                    ) => true,
                    (bound, _) => bound.known_boundary(facts) == Some(Extreme::Minimum),
                };
                if !min {
                    return None;
                }
                "implicitly performing saturating subtraction"
            },
            Form::Difference(operands) => {
                let ty = read_type(facts, *operands.first()?)?;
                if !matches!(IntegerType::from_type(ty)?, IntegerType::Unsigned(_))
                    || operands
                        .iter()
                        .any(|range| read_type(facts, *range) != Some(ty))
                {
                    return None;
                }
                "manual arithmetic check found"
            },
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message,
        })
    }
}

fn decrement(branch: &ast::IfExpr) -> Option<Guard> {
    let (mut expression, _) = only_expr(&branch.then_branch()?)?;
    let update = loop {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only a single assignment may be guarded"
        )]
        match strip(expression)? {
            Expr::BlockExpr(block) => (expression, _) = only_expr(&block)?,
            Expr::BinExpr(update) => break update,
            _ => return None,
        }
    };
    let target = strip(update.lhs()?)?;
    let Expr::PathExpr(_) = target else {
        return None;
    };
    let amount = match update.op_kind()? {
        BinaryOp::Assignment {
            op: Some(ArithOp::Sub),
        } => update.rhs()?,
        BinaryOp::Assignment { op: None } => {
            let Expr::BinExpr(subtraction) = strip(update.rhs()?)? else {
                return None;
            };
            if subtraction.op_kind()? != BinaryOp::ArithOp(ArithOp::Sub)
                || !same_place(&target, &strip(subtraction.lhs()?)?)
            {
                return None;
            }
            subtraction.rhs()?
        },
        BinaryOp::Assignment { .. }
        | BinaryOp::ArithOp(_)
        | BinaryOp::CmpOp(_)
        | BinaryOp::LogicOp(_) => return None,
    };
    if literal_integer(amount)?.0 != 1 {
        return None;
    }
    let guard = Guard::lower(branch.condition()?, &target)?;
    matches!(
        guard.relation,
        CmpOp::Eq { negated: true }
            | CmpOp::Ord {
                ordering: Ordering::Greater,
                strict: true
            }
    )
    .then_some(guard)
}

fn difference(branch: &ast::IfExpr, other: ast::BlockExpr) -> Option<Vec<TextRange>> {
    let (CmpOp::Ord { ordering, .. }, left, right) = comparison(branch.condition()?)? else {
        return None;
    };
    let (greater, lesser) = if ordering == Ordering::Greater {
        (left, right)
    } else {
        (right, left)
    };
    let then = peel_tails(Expr::BlockExpr(branch.then_branch()?))?;
    let other = peel_tails(Expr::BlockExpr(other))?;
    let (subtract, left, right) = if literal_integer(then.clone()).is_some_and(|(n, _)| n == 0) {
        (other, lesser, greater)
    } else if literal_integer(other).is_some_and(|(n, _)| n == 0) {
        (then, greater, lesser)
    } else {
        return None;
    };
    let Expr::BinExpr(subtract) = subtract else {
        return None;
    };
    if subtract.op_kind()? != BinaryOp::ArithOp(ArithOp::Sub) {
        return None;
    }
    let mut operands = Vec::new();
    equivalent(left, strip(subtract.lhs()?)?, &mut operands)?;
    equivalent(right, strip(subtract.rhs()?)?, &mut operands)?;
    Some(operands)
}

/// Compare leaves of repeated arithmetic as well as the results. This excludes
/// arithmetic implemented by a user type even if its output is primitive.
fn equivalent(left: Expr, right: Expr, operands: &mut Vec<TextRange>) -> Option<()> {
    operands.extend([left.syntax().text_range(), right.syntax().text_range()]);
    if same_place(&left, &right)
        || literal_integer(left.clone())
            .zip(literal_integer(right.clone()))
            .is_some_and(|((l, _), (r, _))| l == r)
    {
        return Some(());
    }
    let (Expr::BinExpr(left), Expr::BinExpr(right)) = (left, right) else {
        return None;
    };
    let op = left.op_kind()?;
    if !matches!(
        op,
        BinaryOp::ArithOp(ArithOp::Add | ArithOp::Sub | ArithOp::Mul)
    ) || right.op_kind()? != op
    {
        return None;
    }
    equivalent(strip(left.lhs()?)?, strip(right.lhs()?)?, operands)?;
    equivalent(strip(left.rhs()?)?, strip(right.rhs()?)?, operands)
}

#[cfg(test)]
#[path = "tests/implicit_saturating_sub.rs"]
mod tests;
