use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, CmpOp, ElseBranch, Expr, HasArgList, Ordering},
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

#[derive(Clone, Copy)]
pub enum BoundOrder {
    Strict,
    AllowEqual,
}

enum Form {
    Branch,
    Methods { outer: TextRange, inner: TextRange },
}

pub struct Site {
    form: Form,
    pub range: TextRange,
    input: TextRange,
    min: Value,
    max: Value,
}

impl Site {
    #[must_use]
    pub fn lower(branch: &ast::IfExpr) -> Option<Self> {
        if !available(branch.syntax()) {
            return None;
        }
        let (first_order, input, first_bound) = branch_bound(branch)?;
        let ElseBranch::IfExpr(inner) = branch.else_branch()? else {
            return None;
        };
        let (second_order, inner_input, second_bound) = branch_bound(&inner)?;
        if !same_place(&input, &inner_input) {
            return None;
        }
        let (min, max) = match (first_order, second_order) {
            (Ordering::Less, Ordering::Greater) => (first_bound, second_bound),
            (Ordering::Greater, Ordering::Less) => (second_bound, first_bound),
            _ => return None,
        };
        let ElseBranch::Block(inner_else) = inner.else_branch()? else {
            return None;
        };
        if !same_place(&peel_tails(Expr::BlockExpr(inner_else))?, &input) {
            return None;
        }
        Some(Self {
            form: Form::Branch,
            range: location(branch.syntax()),
            input: input.syntax().text_range(),
            min: Value::with_names(&min)?,
            max: Value::with_names(&max)?,
        })
    }

    #[must_use]
    pub fn methods(call: &ast::MethodCallExpr) -> Option<Self> {
        let Expr::MethodCallExpr(inner) = call.receiver()? else {
            return None;
        };
        let bound = |method: &ast::MethodCallExpr| {
            let mut args = method.arg_list()?.args();
            let value = args.next()?;
            args.next().is_none().then_some(value)
        };
        let (min, max) = match (inner.name_ref()?.text(), call.name_ref()?.text()) {
            ("max", "min") => (bound(&inner)?, bound(call)?),
            ("min", "max") => (bound(call)?, bound(&inner)?),
            _ => return None,
        };
        if !available(call.syntax()) {
            return None;
        }
        Some(Self {
            form: Form::Methods {
                outer: call.syntax().text_range(),
                inner: inner.syntax().text_range(),
            },
            range: location(call.syntax()),
            input: inner.receiver()?.syntax().text_range(),
            min: Value::with_names(&min)?,
            max: Value::with_names(&max)?,
        })
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        let mut asks = vec![crate::ask(self.input, whippy_evidence::Want::Type)];
        if let Form::Methods { outer, inner } = self.form {
            asks.extend(
                [outer, inner].map(|range| crate::ask(range, whippy_evidence::Want::OrdMinMax)),
            );
        }
        self.min.asks(&mut asks);
        self.max.asks(&mut asks);
        asks
    }

    #[must_use]
    pub fn check(&self, facts: &Facts, bound_order: BoundOrder) -> Option<Candidate> {
        if let Form::Methods { outer, inner } = self.form
            && ![outer, inner].into_iter().all(|range| {
                let ask = crate::ask(range, whippy_evidence::Want::OrdMinMax);
                facts.holds(ask.span, ask.want)
            })
        {
            return None;
        }
        let ty = read_type(facts, self.input)?;
        let integer = crate::operator_value::IntegerType::from_type(ty)?;
        let min = self.min.integer(integer, facts)?;
        let max = self.max.integer(integer, facts)?;
        let ordering = min.compare(max)?;
        let ordered = match bound_order {
            BoundOrder::Strict => ordering.is_lt(),
            BoundOrder::AllowEqual => ordering.is_le(),
        };
        ordered.then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "using a clamp pattern instead of the clamp function",
        })
    }
}

fn branch_bound(branch: &ast::IfExpr) -> Option<(Ordering, Expr, Expr)> {
    let (CmpOp::Ord { ordering, .. }, left, right) = comparison(branch.condition()?)? else {
        return None;
    };
    let (result, _) = only_expr(&branch.then_branch()?)?;
    let result = strip(result)?;
    if same_written_value(&result, &right) {
        Some((ordering, left, right))
    } else if same_written_value(&result, &left) {
        let reversed = match ordering {
            Ordering::Less => Ordering::Greater,
            Ordering::Greater => Ordering::Less,
        };
        Some((reversed, right, left))
    } else {
        None
    }
}

fn available(node: &ra_ap_syntax::SyntaxNode) -> bool {
    !crate::saturating_guard::in_constant_context(node)
        && crate::written_msrv::supports_at(node, (1, 50))
}

fn same_written_value(left: &Expr, right: &Expr) -> bool {
    same_place(left, right) || left.syntax().text() == right.syntax().text()
}

#[cfg(test)]
#[path = "tests/manual_clamp.rs"]
mod tests;
