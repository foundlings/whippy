use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, CmpOp, ElseBranch, Expr, HasArgList, HasName, Ordering},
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
    UnsignedZero,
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
        let (inner, end) = match branch.else_branch() {
            Some(ElseBranch::IfExpr(inner)) => (inner, location(branch.syntax())),
            Some(_) => return None,
            None => {
                let stmt = ast::ExprStmt::cast(branch.syntax().parent()?)?;
                if stmt.semicolon_token().is_some() {
                    return None;
                }
                let next = stmt.syntax().next_sibling()?;
                let inner = if let Some(stmt) = ast::ExprStmt::cast(next.clone()) {
                    if stmt.semicolon_token().is_some() {
                        return None;
                    }
                    ast::IfExpr::cast(stmt.expr()?.syntax().clone())?
                } else {
                    ast::IfExpr::cast(next)?
                };
                if inner.else_branch().is_some() {
                    return None;
                }
                let range = location(branch.syntax()).cover(location(inner.syntax()));
                (inner, range)
            },
        };
        let (first, second) = match inner.else_branch() {
            Some(ElseBranch::Block(tail)) => {
                let first = branch_bound(branch, false)?;
                if !same_place(&peel_tails(Expr::BlockExpr(tail))?, &first.input) {
                    return None;
                }
                (first, branch_bound(&inner, false)?)
            },
            None => (branch_bound(branch, true)?, branch_bound(&inner, true)?),
            _ => return None,
        };
        if !same_place(&first.input, &second.input) {
            return None;
        }
        Self::from_bounds(end, first.input.syntax().text_range(), first, second)
    }

    pub(crate) fn guarded(value: &ast::MatchExpr) -> Option<Self> {
        let list = value.match_arm_list()?;
        let mut arms = list.arms();
        let first = guarded_bound(&arms.next()?)?;
        let second = guarded_bound(&arms.next()?)?;
        let last = arms.next()?;
        if arms.next().is_some()
            || last.guard().is_some()
            || !uses_binding(&last, &arm_value(&last)?)?
            || !available(value.syntax())
        {
            return None;
        }
        Self::from_bounds(
            location(value.syntax()),
            value.expr()?.syntax().text_range(),
            first,
            second,
        )
    }

    fn from_bounds(
        range: TextRange,
        input: TextRange,
        first: Bound,
        second: Bound,
    ) -> Option<Self> {
        let (lower, upper) = match (first.edge, second.edge) {
            (Edge::Lower | Edge::Zero, Edge::Upper) => (first, second),
            (Edge::Upper, Edge::Lower | Edge::Zero) => (second, first),
            _ => return None,
        };
        Some(Self {
            form: if matches!(lower.edge, Edge::Zero) {
                Form::UnsignedZero
            } else {
                Form::Branch
            },
            range,
            input,
            min: Value::with_names(&lower.limit)?,
            max: Value::with_names(&upper.limit)?,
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
        if matches!(self.form, Form::UnsignedZero)
            && !matches!(integer, crate::operator_value::IntegerType::Unsigned(_))
        {
            return None;
        }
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

pub struct FloatSite {
    pub(crate) range: TextRange,
    pub(crate) ask: Ask,
}

impl FloatSite {
    pub(crate) fn branch(branch: &ast::IfExpr) -> Option<Self> {
        let ElseBranch::IfExpr(inner) = branch.else_branch()? else {
            return None;
        };
        let ElseBranch::Block(tail) = inner.else_branch()? else {
            return None;
        };
        let first = branch_bound(branch, false)?;
        let second = branch_bound(&inner, false)?;
        if !same_place(&first.input, &second.input)
            || !same_place(&first.input, &peel_tails(Expr::BlockExpr(tail))?)
            || !available(branch.syntax())
        {
            return None;
        }
        let (lower, upper) = match (first.edge, second.edge) {
            (Edge::Lower, Edge::Upper) => (first.limit, second.limit),
            (Edge::Upper, Edge::Lower) => (second.limit, first.limit),
            _ => return None,
        };
        let form = whippy_evidence::FloatClamp::Branch {
            lower: crate::span(lower.syntax().text_range()),
            upper: crate::span(upper.syntax().text_range()),
        };
        Some(Self {
            range: location(branch.syntax()),
            ask: crate::ask(first.input.syntax().text_range(), Want::FloatClamp(form)),
        })
    }

    pub(crate) fn calls(call: &ast::CallExpr) -> Option<Self> {
        let Expr::PathExpr(path) = call.expr()? else {
            return None;
        };
        let path = path.path()?;
        if !matches!(path.segment()?.name_ref()?.text(), "min" | "max")
            || path.qualifier().is_none()
        {
            return None;
        }
        let (a, b) = arguments(call)?;
        if !(matches!(a, Expr::CallExpr(_)) || matches!(b, Expr::CallExpr(_)))
            || !available(call.syntax())
        {
            return None;
        }
        Some(Self {
            range: location(call.syntax()),
            ask: crate::ask(
                call.syntax().text_range(),
                Want::FloatClamp(whippy_evidence::FloatClamp::Calls),
            ),
        })
    }

    pub(crate) fn check(&self, facts: &Facts, order: BoundOrder) -> Option<Candidate> {
        use whippy_evidence::ClampOrder;
        let Answer::FloatClamp(result) = facts.answer(self.ask.span, self.ask.want)? else {
            return None;
        };
        let ordering = match result {
            ClampOrder::Increasing => std::cmp::Ordering::Less,
            ClampOrder::Equal => std::cmp::Ordering::Equal,
            ClampOrder::Rejected => return None,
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
        message: "clamp-like pattern without using clamp function",
    })
}

#[derive(Clone, Copy)]
enum Edge {
    Lower,
    Upper,
    Zero,
}

struct Bound {
    edge: Edge,
    input: Expr,
    limit: Expr,
}

fn uses_binding(arm: &ast::MatchArm, input: &Expr) -> Option<bool> {
    let ast::Pat::IdentPat(binding) = arm.pat()? else {
        return None;
    };
    Some(
        binding.pat().is_none()
            && binding.ref_token().is_none()
            && input.syntax().text() == binding.name()?.syntax().text(),
    )
}

fn arm_value(arm: &ast::MatchArm) -> Option<Expr> {
    let value = strip(arm.expr()?)?;
    if matches!(value, Expr::BlockExpr(_)) {
        peel_tails(value)
    } else {
        Some(value)
    }
}

fn guarded_bound(arm: &ast::MatchArm) -> Option<Bound> {
    let bound = bound(arm.guard()?.condition()?, arm_value(arm)?)?;
    uses_binding(arm, &bound.input)?.then_some(bound)
}

fn branch_bound(branch: &ast::IfExpr, assignment: bool) -> Option<Bound> {
    let (result, _) = only_expr(&branch.then_branch()?)?;
    let result = strip(result)?;
    if !assignment {
        return bound(branch.condition()?, result);
    }
    let Expr::BinExpr(assign) = result else {
        return None;
    };
    if assign.op_kind()? != (ast::BinaryOp::Assignment { op: None }) {
        return None;
    }
    let value = bound(branch.condition()?, strip(assign.rhs()?)?)?;
    same_place(&value.input, &strip(assign.lhs()?)?).then_some(value)
}

fn bound(condition: Expr, result: Expr) -> Option<Bound> {
    let (op, left, right) = comparison(condition)?;
    if op == (CmpOp::Eq { negated: false }) {
        let literal =
            |expr: &Expr| crate::operator_value::literal_integer(expr.clone()).map(|(n, _)| n);
        if literal(&result) != Some(1) {
            return None;
        }
        let input = if literal(&left) == Some(0) {
            right
        } else if literal(&right) == Some(0) {
            left
        } else {
            return None;
        };
        return Some(Bound {
            edge: Edge::Zero,
            input,
            limit: result,
        });
    }
    let (op, input, limit) = if same_written_value(&result, &right) {
        (op, left, right)
    } else if same_written_value(&result, &left) {
        (crate::operator_site::reverse(op), right, left)
    } else {
        return None;
    };
    let edge = match op {
        CmpOp::Ord {
            ordering: Ordering::Less,
            ..
        } => Edge::Lower,
        CmpOp::Ord {
            ordering: Ordering::Greater,
            ..
        } => Edge::Upper,
        CmpOp::Eq { .. } => return None,
    };
    Some(Bound { edge, input, limit })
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
