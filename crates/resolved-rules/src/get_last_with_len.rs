use crate::collection_expression::{small_integer, SmallInteger, method, one_argument, ungroup};
use ra_ap_syntax::{
    ast::{self, HasArgList},
    AstNode, SyntaxNode, TextRange,
};
use whippy_candidate::Candidate;
use whippy_evidence::{
    collection_use::CollectionUse, IndexedCollection, Indexing, Answer, Ask, Facts, Want,
};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::get_last_with_len",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    call: TextRange,
    length: TextRange,
    index: Option<Ask>,
}

impl Site {
    #[must_use]
    pub fn lower(call: &ast::MethodCallExpr, node: &SyntaxNode) -> Option<Self> {
        let ast::Expr::BinExpr(index) = ungroup(one_argument(call)?)? else {
            return None;
        };
        if index.op_kind()? != ast::BinaryOp::ArithOp(ast::ArithOp::Sub)
            || small_integer(index.rhs()?) != Some(SmallInteger::One)
        {
            return None;
        }
        let len = method(index.lhs()?, "len")?;
        if len.arg_list()?.args().next().is_some() {
            return None;
        }
        let left = ungroup(call.receiver()?)?;
        let right = ungroup(len.receiver()?)?;
        let index =
            if let (ast::Expr::IndexExpr(left), ast::Expr::IndexExpr(right)) = (&left, &right) {
                let (left_index, right_index) = (ungroup(left.index()?)?, ungroup(right.index()?)?);
                if !is_literal_index(&left_index)
                    || !same_text(left_index.syntax(), right_index.syntax())
                    || !same_place(left.base()?, right.base()?)
                {
                    return None;
                }
                Some(crate::ask(left.syntax().text_range(), Want::Indexing))
            } else if same_place(left, right) {
                None
            } else {
                return None;
            };
        Some(Self {
            range: crate::code_range(node),
            call: node.text_range(),
            length: len.syntax().text_range(),
            index,
        })
    }

    pub fn asks(self) -> impl Iterator<Item = Ask> {
        [
            crate::ask(
                self.call,
                Want::CollectionUse(CollectionUse::SliceOrDequeGet),
            ),
            crate::ask(self.length, Want::CollectionUse(CollectionUse::Length)),
        ]
        .into_iter()
        .chain(self.index)
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        self.asks()
            .all(|ask| {
                if ask.want == Want::Indexing {
                    matches!(
                        facts.answer(ask.span, ask.want),
                        Some(Answer::Indexing(Some(Indexing {
                            collection: IndexedCollection::Array { .. }
                                | IndexedCollection::SliceOrVec,
                            ..
                        })))
                    )
                } else {
                    facts.holds(ask.span, ask.want)
                }
            })
            .then_some(Candidate {
                range: self.range,
                lint: &LINT,
                message: "accessing the last element by subtracting one from the length",
            })
    }
}

fn is_literal_index(expr: &ast::Expr) -> bool {
    matches!(expr, ast::Expr::Literal(literal) if matches!(literal.kind(), ast::LiteralKind::IntNumber(_)))
}

fn same_place(left: ast::Expr, right: ast::Expr) -> bool {
    match (ungroup(left), ungroup(right)) {
        (Some(ast::Expr::PathExpr(left)), Some(ast::Expr::PathExpr(right))) => {
            same_text(left.syntax(), right.syntax())
        },
        (Some(ast::Expr::FieldExpr(left)), Some(ast::Expr::FieldExpr(right))) => {
            let (Some(left_receiver), Some(right_receiver)) = (left.expr(), right.expr()) else {
                return false;
            };
            left.name_ref()
                .zip(right.name_ref())
                .is_some_and(|(left, right)| {
                    same_text(left.syntax(), right.syntax())
                        && same_place(left_receiver, right_receiver)
                })
        },
        _ => false,
    }
}

fn same_text(left: &SyntaxNode, right: &SyntaxNode) -> bool {
    left.text() == right.text()
}

#[cfg(test)]
#[path = "tests/get_last_with_len.rs"]
mod tests;
