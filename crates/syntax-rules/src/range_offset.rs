use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, ArithOp, BinaryOp, Expr, LiteralKind, RangeItem, RangeOp},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Type, Want};
use whippy_levels::Lint;
use crate::{
    range_context::{Context, ask},
    range_literals::{integer, magnitude, unparen},
};

#[derive(Clone, Copy)]
pub(crate) enum Offset {
    PlusOne,
    MinusOne,
}

pub struct RangeOffset {
    pub range: TextRange,
    context: Context,
    operand: Option<TextRange>,
    offset: Offset,
}

fn one(expr: &Expr) -> bool {
    let Some(Expr::Literal(literal)) = unparen(expr.clone()) else {
        return false;
    };
    let LiteralKind::IntNumber(number) = literal.kind() else {
        return false;
    };
    magnitude(&number) == Some(1)
}

impl RangeOffset {
    pub(crate) fn lower(node: &SyntaxNode, offset: Offset) -> Option<Self> {
        let range = ast::RangeExpr::cast(node.clone())?;
        range.start()?;
        let Expr::BinExpr(binary) = unparen(range.end()?)? else {
            return None;
        };
        let left = binary.lhs()?;
        let right = binary.rhs()?;
        let operand = match (offset, range.op_kind()?, binary.op_kind()?) {
            (Offset::PlusOne, RangeOp::Exclusive, BinaryOp::ArithOp(ArithOp::Add)) => {
                if one(&right) {
                    left
                } else if one(&left) {
                    right
                } else {
                    return None;
                }
            },
            (Offset::MinusOne, RangeOp::Inclusive, BinaryOp::ArithOp(ArithOp::Sub))
                if one(&right) =>
            {
                left
            },
            _ => return None,
        };
        let context = Context::of(node);
        if matches!(context, Context::Other) {
            return None;
        }
        let operand = unparen(operand)?;
        let requested = integer(&operand)
            .is_none()
            .then(|| operand.syntax().text_range());
        Some(Self {
            range: node.text_range(),
            context,
            operand: requested,
            offset,
        })
    }

    pub fn asks(&self) -> impl Iterator<Item = Ask> {
        [
            self.operand.map(|range| ask(range, Want::Type)),
            self.context.index_question(),
        ]
        .into_iter()
        .flatten()
    }

    #[must_use]
    pub fn lint(&self) -> &'static Lint<'static> {
        match self.offset {
            Offset::PlusOne => &crate::range_plus_one::LINT,
            Offset::MinusOne => &crate::range_minus_one::LINT,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if let Some(range) = self.operand
            && !matches!(
                facts.type_of(ask(range, Want::Type).span),
                Some(Type::Integer(_))
            )
        {
            return None;
        }
        if matches!(self.context, Context::Index(_)) && !self.context.is_builtin_index(facts) {
            return None;
        }
        Some(Candidate {
            lint: self.lint(),
            range: self.range,
            message: match self.offset {
                Offset::PlusOne => "an inclusive range would be more readable",
                Offset::MinusOne => "an exclusive range would be more readable",
            },
        })
    }
}
