use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, CmpOp, ElseBranch, Expr, HasArgList, Ordering},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Constant, Facts, StandardItem, Want};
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
        finding(self.range, min.compare(max)?, bound_order)
    }
}

/// Nested free calls with one runtime operand and two constant bounds.
pub struct FreeCalls {
    pub range: TextRange,
    outer: TextRange,
    inner: TextRange,
    input: Ask,
    outer_bound: Value,
    inner_bound: Value,
}

impl FreeCalls {
    pub(crate) fn lower(call: &ast::CallExpr) -> Vec<Self> {
        let Some((left, right)) = arguments(call) else {
            return Vec::new();
        };
        [(&left, &right), (&right, &left)]
            .into_iter()
            .flat_map(|(nested, bound)| Self::nest(call, nested, bound))
            .collect()
    }

    fn nest(outer: &ast::CallExpr, nested: &Expr, bound: &Expr) -> Vec<Self> {
        let Expr::CallExpr(inner) = nested else {
            return Vec::new();
        };
        let Some((left, right)) = arguments(inner) else {
            return Vec::new();
        };
        if !available(outer.syntax()) {
            return Vec::new();
        }
        [(&left, &right), (&right, &left)]
            .into_iter()
            .filter_map(|(input, inner_bound)| {
                matches!(input, Expr::PathExpr(_)).then_some(())?;
                Some(Self {
                    range: location(outer.syntax()),
                    outer: outer.syntax().text_range(),
                    inner: inner.syntax().text_range(),
                    input: crate::ask(input.syntax().text_range(), Want::DirectConstant),
                    outer_bound: Value::with_names(bound)?,
                    inner_bound: Value::with_names(inner_bound)?,
                })
            })
            .collect()
    }

    pub(crate) fn asks(&self) -> Vec<Ask> {
        let mut asks = vec![
            self.input,
            Ask {
                want: Want::Type,
                ..self.input
            },
        ];
        for range in [self.outer, self.inner] {
            asks.extend(
                [StandardItem::ComparisonMin, StandardItem::ComparisonMax]
                    .map(|item| crate::ask(range, Want::StandardItem(item))),
            );
        }
        self.outer_bound.asks(&mut asks);
        self.inner_bound.asks(&mut asks);
        asks
    }

    pub(crate) fn check(&self, facts: &Facts, order: BoundOrder) -> Option<Candidate> {
        if facts.answer(self.input.span, self.input.want)
            != Some(&Answer::Constant(Constant::Runtime))
        {
            return None;
        }
        let ty = crate::operator_value::IntegerType::from_type(facts.type_of(self.input.span)?)?;
        let outer = self.outer_bound.integer(ty, facts)?;
        let inner = self.inner_bound.integer(ty, facts)?;
        let resolves = |range, item| {
            let ask = crate::ask(range, Want::StandardItem(item));
            facts.holds(ask.span, ask.want)
        };
        let ordering = if resolves(self.outer, StandardItem::ComparisonMin)
            && resolves(self.inner, StandardItem::ComparisonMax)
        {
            inner.compare(outer)?
        } else if resolves(self.outer, StandardItem::ComparisonMax)
            && resolves(self.inner, StandardItem::ComparisonMin)
        {
            outer.compare(inner)?
        } else {
            return None;
        };
        finding(self.range, ordering, order)
    }
}

fn arguments(call: &ast::CallExpr) -> Option<(Expr, Expr)> {
    if !matches!(call.expr()?, Expr::PathExpr(_)) {
        return None;
    }
    let mut args = call.arg_list()?.args();
    let left = strip(args.next()?)?;
    let right = strip(args.next()?)?;
    args.next().is_none().then_some((left, right))
}

fn finding(
    range: TextRange,
    ordering: std::cmp::Ordering,
    bound_order: BoundOrder,
) -> Option<Candidate> {
    let ordered = match bound_order {
        BoundOrder::Strict => ordering.is_lt(),
        BoundOrder::AllowEqual => ordering.is_le(),
    };
    ordered.then_some(Candidate {
        lint: &LINT,
        range,
        message: "using a clamp pattern instead of the clamp function",
    })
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
