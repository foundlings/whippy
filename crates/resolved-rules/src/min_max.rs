use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasArgList},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, ClampOrder, Constant, Facts, FloatClamp, StandardItem, Type, Want};
use whippy_levels::{Level, Lint};

use crate::operator_value::{IntegerType, Value, strip, literal_integer};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::min_max",
    groups: &["clippy::all", "clippy::default", "clippy::correctness"],
    default: Level::Deny,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Operation {
    Min,
    Max,
}

#[derive(Clone, Copy)]
enum Call {
    Method(Operation),
    Free,
}

struct Pair {
    call: Call,
    range: TextRange,
    bound: ast::Expr,
    input: ast::Expr,
}

fn bound(expr: &ast::Expr) -> bool {
    matches!(expr, ast::Expr::Literal(_)) || Value::local(expr).is_some()
}

fn float_literal(expr: &ast::Expr) -> bool {
    let ast::Expr::Literal(literal) = expr else {
        return false;
    };
    match literal.kind() {
        ast::LiteralKind::FloatNumber(_) => true,
        ast::LiteralKind::IntNumber(number) => matches!(number.suffix(), Some("f32" | "f64")),
        ast::LiteralKind::String(_)
        | ast::LiteralKind::ByteString(_)
        | ast::LiteralKind::CString(_)
        | ast::LiteralKind::Char(_)
        | ast::LiteralKind::Byte(_)
        | ast::LiteralKind::Bool(_) => false,
    }
}

impl Pair {
    fn new(call: Call, range: TextRange, left: ast::Expr, right: ast::Expr) -> Option<Self> {
        let left = strip(left)?;
        let right = strip(right)?;
        let (bound, input) = match (bound(&left), bound(&right)) {
            (true, false) => (left, right),
            (false, true) => (right, left),
            _ => return None,
        };
        Some(Self {
            call,
            range,
            bound,
            input,
        })
    }
    fn method(call: &ast::MethodCallExpr) -> Option<Self> {
        let op = match call.name_ref()?.text() {
            "min" => Operation::Min,
            "max" => Operation::Max,
            _ => return None,
        };
        let mut args = call.arg_list()?.args();
        let arg = args.next()?;
        args.next().is_none().then_some(())?;
        Self::new(
            Call::Method(op),
            call.syntax().text_range(),
            call.receiver()?,
            arg,
        )
    }
    fn free(call: &ast::CallExpr) -> Option<Self> {
        if !matches!(call.expr()?, ast::Expr::PathExpr(_)) {
            return None;
        }
        let mut args = call.arg_list()?.args();
        let (left, right) = (args.next()?, args.next()?);
        args.next().is_none().then_some(())?;
        Self::new(Call::Free, call.syntax().text_range(), left, right)
    }
    fn question(&self, op: Operation) -> Option<Ask> {
        let want = match self.call {
            Call::Method(actual) if actual == op => Want::OrdMinMax,
            Call::Method(_) => return None,
            Call::Free => Want::StandardItem(match op {
                Operation::Min => StandardItem::ComparisonMin,
                Operation::Max => StandardItem::ComparisonMax,
            }),
        };
        Some(crate::ask(self.range, want))
    }
}

enum Bounds {
    Integer(Value, Value),
    Text(std::cmp::Ordering),
    Float(Ask),
}
struct Case {
    outer: Operation,
    proof: [Ask; 2],
}
pub struct Site {
    pub range: TextRange,
    input: TextRange,
    cases: Vec<Case>,
    bounds: Bounds,
}

impl Site {
    #[must_use]
    pub fn lower(call: &ast::MethodCallExpr, node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        Self::nested(&Pair::method(call)?, node)
    }
    pub(crate) fn free(call: &ast::CallExpr, node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        Self::nested(&Pair::free(call)?, node)
    }
    fn nested(outer: &Pair, node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        use Operation::{Min, Max};
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only nested min or max calls can make the outer bound redundant"
        )]
        let inner = match &outer.input {
            ast::Expr::MethodCallExpr(call) => Pair::method(call)?,
            ast::Expr::CallExpr(call) => Pair::free(call)?,
            _ => return None,
        };
        let cases: Vec<_> = [(Min, Max), (Max, Min)]
            .into_iter()
            .filter_map(|(a, b)| {
                Some(Case {
                    outer: a,
                    proof: [outer.question(a)?, inner.question(b)?],
                })
            })
            .collect();
        if cases.is_empty() {
            return None;
        }
        let bounds = if let (ast::Expr::Literal(a), ast::Expr::Literal(b)) =
            (&outer.bound, &inner.bound)
            && let (ast::LiteralKind::String(a), ast::LiteralKind::String(b)) = (a.kind(), b.kind())
        {
            Bounds::Text(a.value().ok()?.cmp(&b.value().ok()?))
        } else if let (Call::Method(op), Call::Method(_)) = (outer.call, inner.call)
            && float_literal(&outer.bound)
            && float_literal(&inner.bound)
        {
            let a = crate::span(outer.bound.syntax().text_range());
            let b = crate::span(inner.bound.syntax().text_range());
            // A constant result requires the min bound to be at most the max bound.
            let (lower, upper) = match op {
                Min => (a, b),
                Max => (b, a),
            };
            Bounds::Float(crate::ask(
                outer.range,
                Want::FloatClamp(FloatClamp::Branch { lower, upper }),
            ))
        } else {
            if let Call::Method(op) = outer.call
                && let (Some((a, _)), Some((b, _))) = (
                    literal_integer(outer.bound.clone()),
                    literal_integer(inner.bound.clone()),
                )
                && !constant(op, a.cmp(&b))
            {
                return None;
            }
            Bounds::Integer(Value::local(&outer.bound)?, Value::local(&inner.bound)?)
        };
        Some(Self {
            range: crate::operator_site::location(node),
            input: inner.input.syntax().text_range(),
            cases,
            bounds,
        })
    }
    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        let mut asks = vec![
            crate::ask(self.input, Want::DirectConstant),
            crate::ask(self.input, Want::Type),
        ];
        if let Bounds::Float(ask) = self.bounds {
            asks.push(ask);
            return asks;
        }
        for case in &self.cases {
            asks.extend(case.proof);
        }
        if let Bounds::Integer(a, b) = &self.bounds {
            a.asks(&mut asks);
            b.asks(&mut asks);
        }
        asks
    }
    fn operation(&self, facts: &Facts) -> Option<Operation> {
        self.cases
            .iter()
            .find(|case| case.proof.iter().all(|q| facts.holds(q.span, q.want)))
            .map(|case| case.outer)
    }
    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let input = crate::span(self.input);
        if facts.answer(input, Want::DirectConstant) != Some(&Answer::Constant(Constant::Runtime)) {
            return None;
        }
        let ty = facts.type_of(input)?;
        let hit = match &self.bounds {
            Bounds::Float(ask) => {
                matches!(ty, Type::Float(_))
                    && matches!(
                        facts.answer(ask.span, ask.want),
                        Some(Answer::FloatClamp(
                            ClampOrder::Increasing | ClampOrder::Equal
                        ))
                    )
            },
            Bounds::Integer(a, b) => {
                let ty = IntegerType::from_type(ty)?;
                constant(
                    self.operation(facts)?,
                    a.integer(ty, facts)?.compare(b.integer(ty, facts)?)?,
                )
            },
            Bounds::Text(order) => constant(self.operation(facts)?, *order),
        };
        hit.then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "this `min`/`max` combination leads to constant result",
        })
    }
}
fn constant(op: Operation, order: std::cmp::Ordering) -> bool {
    match op {
        Operation::Min => order.is_le(),
        Operation::Max => order.is_ge(),
    }
}

#[cfg(test)]
#[path = "tests/min_max.rs"]
mod tests;
