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

enum Use {
    Ordinary(Context),
    Argument(String),
}

fn argument(node: &SyntaxNode) -> Option<()> {
    let mut current = node.clone();
    loop {
        let parent = current.parent()?;
        if ast::ArgList::can_cast(parent.kind()) {
            return Some(());
        }
        let list = ast::StmtList::cast(parent)?;
        if list.tail_expr()?.syntax() != &current {
            return None;
        }
        current = ast::BlockExpr::cast(list.syntax().parent()?)?
            .syntax()
            .clone();
    }
}

pub struct RangeOffset {
    pub range: TextRange,
    context: Use,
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
        let start = range.start()?;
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
        let operand = unparen(operand)?;
        let context = match Context::of(node) {
            Context::Other => {
                if !matches!(offset, Offset::PlusOne)
                    || !matches!(start, Expr::Literal(_))
                    || !matches!(operand, Expr::Literal(_))
                {
                    return None;
                }
                argument(node)?;
                integer(&start)?;
                integer(&operand)?;
                if node
                    .descendants_with_tokens()
                    .any(|el| el.kind() == ra_ap_syntax::SyntaxKind::COMMENT)
                {
                    return None;
                }
                Use::Argument(format!(
                    "{}..={}",
                    start.syntax().text(),
                    operand.syntax().text()
                ))
            },
            other => Use::Ordinary(other),
        };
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
            match &self.context {
                Use::Argument(_) => Some(ask(self.range, Want::InclusiveRangeArgument)),
                Use::Ordinary(context) => context.index_question(),
            },
        ]
        .into_iter()
        .flatten()
    }

    #[must_use]
    pub fn replacement(&self) -> Option<&str> {
        match &self.context {
            Use::Argument(text) => Some(text),
            Use::Ordinary(_) => None,
        }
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
        match &self.context {
            Use::Argument(_) => {
                let query = ask(self.range, Want::InclusiveRangeArgument);
                if !facts.holds(query.span, query.want) {
                    return None;
                }
            },
            Use::Ordinary(context @ Context::Index(_)) if !context.is_builtin_index(facts) => {
                return None;
            },
            Use::Ordinary(_) => (),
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
