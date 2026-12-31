//! A conjunction of two comparisons over one stable input.
use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, BinaryOp, CmpOp, Expr, Ordering},
};
use whippy_evidence::{Answer, Ask, Constant, Facts, Want, ClampOrder, FloatClamp};

use crate::operator_site::{reverse, same_place};
use crate::operator_value::{IntegerType, Value, read_type, strip};

pub struct Conjunction {
    pub(crate) range: TextRange,
    left: Bound,
    right: Bound,
    bounds: Bounds,
}

enum Bounds {
    Integers(Value, Value),
    Literal(std::cmp::Ordering),
    Float {
        question: Ask,
        reversed: bool,
        integers: Option<(Value, Value)>,
    },
}

fn array(expr: &ast::ArrayExpr) -> Option<Vec<u128>> {
    let ast::ArrayExprKind::ElementList(items) = expr.kind() else {
        return None;
    };
    items
        .map(|item| crate::operator_value::literal_integer(item).map(|(n, _)| n))
        .collect()
}

fn float_candidate(expr: &Expr) -> bool {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only float literals and paths request floating point bound evidence"
    )]
    match expr {
        Expr::Literal(value) => matches!(value.kind(), ast::LiteralKind::FloatNumber(_)),
        Expr::PathExpr(_) => true,
        _ => false,
    }
}

#[derive(Clone, Copy)]
enum Purpose {
    Contradiction,
    Containment,
}

fn float_literal(expr: &Expr) -> bool {
    let literal = |value: &Expr| {
        matches!(value, Expr::Literal(lit)
        if matches!(lit.kind(), ast::LiteralKind::FloatNumber(_)))
    };
    literal(expr)
        || matches!(expr, Expr::PrefixExpr(prefix)
        if prefix.op_kind() == Some(ast::UnaryOp::Neg)
            && prefix.expr().as_ref().is_some_and(literal))
}

impl Bounds {
    fn lower(left: &Expr, right: &Expr, a: &Bound, b: &Bound, purpose: Purpose) -> Option<Self> {
        let integers = Value::with_names(left).zip(Value::with_names(right));
        let float_pair = match purpose {
            Purpose::Contradiction => float_candidate(left) && float_candidate(right),
            Purpose::Containment => float_literal(left) && float_literal(right),
        };
        if a.direction != b.direction && float_pair {
            // The worker proves increasing order only. Contradictions require
            // upper < lower, while containment requires lower < upper.
            let reversed = match purpose {
                Purpose::Contradiction => a.direction == Ordering::Greater,
                Purpose::Containment => a.direction == Ordering::Less,
            };
            let (first, second) = if reversed { (b, a) } else { (a, b) };
            let form = FloatClamp::Branch {
                lower: crate::span(first.constant),
                upper: crate::span(second.constant),
            };
            return Some(Self::Float {
                question: crate::ask(a.constant, Want::FloatClamp(form)),
                reversed,
                integers,
            });
        }
        if let Some((l, r)) = integers {
            return Some(Self::Integers(l, r));
        }
        if a.direction == b.direction {
            return None;
        }
        let order = match (left, right) {
            (Expr::Literal(l), Expr::Literal(r)) => match (l.kind(), r.kind()) {
                (ast::LiteralKind::String(l), ast::LiteralKind::String(r)) => {
                    l.value().ok()?.cmp(&r.value().ok()?)
                },
                (ast::LiteralKind::Char(l), ast::LiteralKind::Char(r)) => {
                    l.value().ok()?.cmp(&r.value().ok()?)
                },
                _ => return None,
            },
            (Expr::ArrayExpr(l), Expr::ArrayExpr(r)) => array(l)?.cmp(&array(r)?),
            _ => return None,
        };
        Some(Self::Literal(order))
    }

    fn order(&self, ty: &whippy_evidence::Type, facts: &Facts) -> Option<std::cmp::Ordering> {
        match self {
            Self::Integers(l, r) => {
                let ty = IntegerType::from_type(ty)?;
                l.integer(ty, facts)?.compare(r.integer(ty, facts)?)
            },
            Self::Literal(order) => Some(*order),
            Self::Float {
                question,
                reversed,
                integers,
            } => {
                if let Some(ty) = IntegerType::from_type(ty) {
                    let (l, r) = integers.as_ref()?;
                    return l.integer(ty, facts)?.compare(r.integer(ty, facts)?);
                }
                #[expect(
                    clippy::wildcard_enum_match_arm,
                    reason = "Unrelated evidence cannot prove an ordered comparison"
                )]
                match facts.answer(question.span, question.want)? {
                    Answer::FloatClamp(ClampOrder::Equal) => Some(std::cmp::Ordering::Equal),
                    Answer::FloatClamp(ClampOrder::Increasing) => Some(if *reversed {
                        std::cmp::Ordering::Greater
                    } else {
                        std::cmp::Ordering::Less
                    }),
                    _ => None,
                }
            },
        }
    }
}

struct Bound {
    subject: TextRange,
    constant: TextRange,
    runtime: Option<Ask>,
    direction: Ordering,
    strict: bool,
}

#[derive(Clone, Copy)]
pub(crate) struct Comparison {
    pub range: TextRange,
    pub lhs: Ordering,
    pub rhs: Ordering,
    pub left_strict: bool,
    pub right_strict: bool,
    pub constants: std::cmp::Ordering,
}

impl Bound {
    fn lower(subject: &Expr, constant: &Expr, op: CmpOp) -> Option<Self> {
        let CmpOp::Ord { ordering, strict } = op else {
            return None;
        };
        let span = subject.syntax().text_range();
        Some(Self {
            subject: span,
            constant: constant.syntax().text_range(),
            runtime: matches!(subject, Expr::PathExpr(_))
                .then(|| crate::ask(span, Want::DirectConstant)),
            direction: ordering,
            strict,
        })
    }

    fn projection(&self) -> Ask {
        crate::ask(
            self.subject,
            Want::OrderedProjection(crate::span(self.constant)),
        )
    }
    fn asks(&self, questions: &mut Vec<Ask>) {
        questions.push(crate::ask(self.subject, Want::Type));
        questions.push(crate::ask(self.constant, Want::Type));
        questions.extend(self.runtime);
    }
}

fn comparison(expr: Expr) -> Option<[(Expr, Expr, CmpOp); 2]> {
    let Expr::BinExpr(bin) = expr else {
        return None;
    };
    let BinaryOp::CmpOp(op @ CmpOp::Ord { .. }) = bin.op_kind()? else {
        return None;
    };
    let lhs = strip(bin.lhs()?)?;
    let rhs = strip(bin.rhs()?)?;
    Some([(lhs.clone(), rhs.clone(), op), (rhs, lhs, reverse(op))])
}

impl Conjunction {
    pub(crate) fn lower(lhs: Expr, rhs: Expr, range: TextRange) -> Option<Self> {
        Self::for_purpose(lhs, rhs, range, Purpose::Contradiction)
    }

    pub(crate) fn interval(lhs: Expr, rhs: Expr, range: TextRange) -> Option<Self> {
        Self::for_purpose(lhs, rhs, range, Purpose::Containment)
    }

    fn for_purpose(lhs: Expr, rhs: Expr, range: TextRange, purpose: Purpose) -> Option<Self> {
        let left = comparison(lhs)?;
        let right = comparison(rhs)?;
        for (left_subject, left_const, left_op) in left {
            for (right_subject, right_const, right_op) in &right {
                if same_place(&left_subject, right_subject)
                    && let Some(left) = Bound::lower(&left_subject, &left_const, left_op)
                    && let Some(right) = Bound::lower(right_subject, right_const, *right_op)
                    && let Some(bounds) =
                        Bounds::lower(&left_const, right_const, &left, &right, purpose)
                {
                    return Some(Self {
                        range,
                        left,
                        right,
                        bounds,
                    });
                }
            }
        }
        None
    }

    pub(crate) fn asks(&self) -> Vec<Ask> {
        let mut questions = Vec::new();
        self.left.asks(&mut questions);
        self.right.asks(&mut questions);
        if self.left.direction != self.right.direction {
            questions.extend([self.left.projection(), self.right.projection()]);
        }
        match &self.bounds {
            Bounds::Integers(l, r) => {
                l.asks(&mut questions);
                r.asks(&mut questions);
            },
            Bounds::Float {
                question, integers, ..
            } => {
                questions.push(*question);
                if let Some((l, r)) = integers {
                    l.asks(&mut questions);
                    r.asks(&mut questions);
                }
            },
            Bounds::Literal(_) => {},
        }
        questions
    }

    pub(crate) fn prove_range(&self, facts: &Facts, conjunction: bool) -> Option<Comparison> {
        let ty = read_type(facts, self.left.subject)?;
        let float = matches!(ty, whippy_evidence::Type::Float(name) if matches!(name.as_str(), "f32" | "f64"));
        if float {
            if !conjunction {
                return None;
            }
        } else {
            IntegerType::from_type(ty)?;
        }
        if read_type(facts, self.left.constant)? != ty {
            return None;
        }
        self.prove(facts)
            .filter(|proof| !float || !proof.constants.is_eq())
    }

    pub(crate) fn prove(&self, facts: &Facts) -> Option<Comparison> {
        let subject_type = read_type(facts, self.left.subject)?;
        let bound_type = read_type(facts, self.left.constant)?;
        if self.left.direction == self.right.direction && bound_type != subject_type {
            return None;
        }
        for bound in [&self.left, &self.right] {
            if read_type(facts, bound.subject)? != subject_type
                || read_type(facts, bound.constant)? != bound_type
            {
                return None;
            }
            if subject_type != bound_type {
                let projection = bound.projection();
                if !facts.holds(projection.span, projection.want) {
                    return None;
                }
            }
            if let Some(question) = bound.runtime
                && facts.answer(question.span, question.want)
                    != Some(&Answer::Constant(Constant::Runtime))
            {
                return None;
            }
        }
        let constants = self.bounds.order(bound_type, facts)?;
        if constants.is_eq() && !self.left.strict && !self.right.strict {
            return None;
        }
        Some(Comparison {
            range: self.range,
            lhs: self.left.direction,
            rhs: self.right.direction,
            left_strict: self.left.strict,
            right_strict: self.right.strict,
            constants,
        })
    }
}
