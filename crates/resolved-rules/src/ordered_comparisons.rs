//! A conjunction of two comparisons over one stable primitive value.
use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{BinaryOp, CmpOp, Expr, Ordering},
};
use whippy_evidence::{Answer, Ask, Constant, Facts, Want};

use crate::operator_site::{reverse, same_place};
use crate::operator_value::{IntegerType, Value, read_type, strip};

pub struct Conjunction {
    pub(crate) range: TextRange,
    left: Bound,
    right: Bound,
}

struct Bound {
    subject: TextRange,
    constant: TextRange,
    value: Value,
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
            value: Value::with_names(constant)?,
            runtime: matches!(subject, Expr::PathExpr(_))
                .then(|| crate::ask(span, Want::DirectConstant)),
            direction: ordering,
            strict,
        })
    }

    fn asks(&self, questions: &mut Vec<Ask>) {
        questions.push(crate::ask(self.subject, Want::Type));
        questions.push(crate::ask(self.constant, Want::Type));
        questions.extend(self.runtime);
        self.value.asks(questions);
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
        let left = comparison(lhs)?;
        let right = comparison(rhs)?;
        for (left_subject, left_const, left_op) in left {
            for (right_subject, right_const, right_op) in &right {
                if same_place(&left_subject, right_subject)
                    && let Some(left) = Bound::lower(&left_subject, &left_const, left_op)
                    && let Some(right) = Bound::lower(right_subject, right_const, *right_op)
                {
                    return Some(Self { range, left, right });
                }
            }
        }
        None
    }

    pub(crate) fn asks(&self) -> Vec<Ask> {
        let mut questions = Vec::new();
        self.left.asks(&mut questions);
        self.right.asks(&mut questions);
        questions
    }

    pub(crate) fn prove(&self, facts: &Facts) -> Option<Comparison> {
        let subject_type = read_type(facts, self.left.subject)?;
        for bound in [&self.left, &self.right] {
            if read_type(facts, bound.subject)? != subject_type
                || read_type(facts, bound.constant)? != subject_type
            {
                return None;
            }
            if let Some(question) = bound.runtime
                && facts.answer(question.span, question.want)
                    != Some(&Answer::Constant(Constant::Runtime))
            {
                return None;
            }
        }
        let ty = IntegerType::from_type(subject_type)?;
        let constants = self
            .left
            .value
            .integer(ty, facts)?
            .compare(self.right.value.integer(ty, facts)?)?;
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
