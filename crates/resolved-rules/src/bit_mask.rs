//! Share operand proof between mask comparisons, including commuted forms.
use crate::{ask, code_range};
use ra_ap_syntax::{
    ast::{self, ArithOp, BinaryOp, CmpOp, Expr, Ordering},
    AstNode, SyntaxNode, TextRange,
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Constant, Facts, Type, Want};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Operation {
    And,
    Or,
    Xor,
}

#[derive(Clone, Copy)]
pub(crate) enum Test {
    Equal,
    Unequal,
    Below(u128),
    AtLeast(u128),
}

pub(crate) struct Proven {
    pub operation: Operation,
    pub mask: u128,
    pub value: u128,
    pub test: Test,
}

pub struct Comparison {
    pub range: TextRange,
    first: Arm,
    other: Option<Arm>,
}

struct Arm {
    operation: Operation,
    left: TextRange,
    right: TextRange,
    bound: TextRange,
    comparison: CmpOp,
}

fn strip(mut expr: Expr) -> Option<Expr> {
    while let Expr::ParenExpr(paren) = expr {
        expr = paren.expr()?;
    }
    Some(expr)
}

fn reverse(comparison: CmpOp) -> CmpOp {
    match comparison {
        CmpOp::Eq { .. } => comparison,
        CmpOp::Ord { ordering, strict } => CmpOp::Ord {
            ordering: match ordering {
                Ordering::Less => Ordering::Greater,
                Ordering::Greater => Ordering::Less,
            },
            strict,
        },
    }
}

impl Arm {
    fn lower(expr: &Expr, bound: &Expr, comparison: CmpOp) -> Option<Self> {
        let Expr::BinExpr(binary) = expr else {
            return None;
        };
        let BinaryOp::ArithOp(operator) = binary.op_kind()? else {
            return None;
        };
        let operation = match operator {
            ArithOp::BitAnd => Operation::And,
            ArithOp::BitOr => Operation::Or,
            ArithOp::BitXor => Operation::Xor,
            ArithOp::Add
            | ArithOp::Sub
            | ArithOp::Mul
            | ArithOp::Div
            | ArithOp::Rem
            | ArithOp::Shl
            | ArithOp::Shr => return None,
        };
        Some(Self {
            operation,
            left: binary.lhs()?.syntax().text_range(),
            right: binary.rhs()?.syntax().text_range(),
            bound: bound.syntax().text_range(),
            comparison,
        })
    }

    fn ranges(&self) -> [TextRange; 3] {
        [self.left, self.right, self.bound]
    }

    fn prove(&self, facts: &Facts) -> Option<Proven> {
        let ty = |r| facts.type_of(ask(r, Want::Type).span);
        let left = ty(self.left)?;
        let Type::Integer(name) = left else {
            return None;
        };
        if left != ty(self.right)? || left != ty(self.bound)? {
            return None;
        }
        let signed = name.starts_with('i');
        if signed && matches!(self.comparison, CmpOp::Ord { .. }) {
            return None;
        }
        // The evaluator uses i128. Do not treat a shifted-out high bit as a value
        // of the comparison's type. Pointer-sized arithmetic needs target data.
        let width = match name.as_str() {
            "u8" | "i8" => 8,
            "u16" | "i16" => 16,
            "u32" | "i32" => 32,
            "u64" | "i64" => 64,
            "u128" | "i128" => 128,
            _ => return None,
        };
        let max = u128::MAX >> 128u32.checked_sub(width)?.checked_add(u32::from(signed))?;
        let constant = |r| {
            let q = ask(r, Want::DirectConstant);
            let Answer::Constant(Constant::Integer(n)) = facts.answer(q.span, q.want)? else {
                return None;
            };
            (*n >= 0 && n.unsigned_abs() <= max).then(|| n.unsigned_abs())
        };
        let mask = constant(self.right).or_else(|| constant(self.left))?;
        let value = constant(self.bound)?;
        let test = match self.comparison {
            CmpOp::Eq { negated: false } => Test::Equal,
            CmpOp::Eq { negated: true } => Test::Unequal,
            CmpOp::Ord {
                ordering: Ordering::Less,
                strict,
            } => Test::Below(value.checked_add(u128::from(!strict))?),
            CmpOp::Ord {
                ordering: Ordering::Greater,
                strict,
            } => Test::AtLeast(value.checked_add(u128::from(strict))?),
        };
        Some(Proven {
            operation: self.operation,
            mask,
            value,
            test,
        })
    }
}

impl Comparison {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let binary = ast::BinExpr::cast(node.clone())?;
        let BinaryOp::CmpOp(op) = binary.op_kind()? else {
            return None;
        };
        let lhs = strip(binary.lhs()?)?;
        let rhs = strip(binary.rhs()?)?;
        let right = Arm::lower(&rhs, &lhs, reverse(op));
        let (first, other) = match Arm::lower(&lhs, &rhs, op) {
            Some(left) => (left, right),
            None => (right?, None),
        };
        Some(Self {
            range: code_range(node),
            first,
            other,
        })
    }

    pub fn asks(&self) -> impl Iterator<Item = Ask> + '_ {
        std::iter::once(&self.first)
            .chain(self.other.as_ref())
            .flat_map(Arm::ranges)
            .flat_map(|span| [ask(span, Want::Type), ask(span, Want::DirectConstant)])
    }

    #[must_use]
    pub fn check(&self, facts: &Facts, verdict: crate::bad_bit_mask::Verdict) -> Option<Candidate> {
        let proof = self
            .first
            .prove(facts)
            .or_else(|| self.other.as_ref()?.prove(facts))?;
        crate::bad_bit_mask::check(&proof, self.range, verdict)
            .or_else(|| crate::ineffective_bit_mask::check(&proof, self.range))
            .or_else(|| crate::verbose_bit_mask::check(&proof, self.range))
    }
}
