use crate::collection_expression::{one_argument, ungroup};
use ra_ap_syntax::{ast, AstNode, SyntaxNode, TextRange};
use whippy_candidate::Candidate;
use whippy_evidence::{collection_use::CollectionUse, Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::comparison_to_empty",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    subject: Ask,
    equality_method: Option<Ask>,
}

impl Site {
    #[must_use]
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Empty comparisons accept only literal and slice patterns"
    )]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let (subject, kind, equality_method) = if let Some(bin) = ast::BinExpr::cast(node.clone()) {
            if !matches!(bin.op_kind()?, ast::BinaryOp::CmpOp(ast::CmpOp::Eq { .. })) {
                return None;
            }
            let left = bin.lhs()?;
            let right = bin.rhs()?;
            if let Some(kind) = empty(right.clone(), Borrowing::Direct) {
                (left, kind, None)
            } else {
                (right, empty(left, Borrowing::Direct)?, None)
            }
        } else if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            if !matches!(call.name_ref()?.text(), "eq" | "ne") {
                return None;
            }
            (
                call.receiver()?,
                empty(one_argument(&call)?, Borrowing::PeelReferences)?,
                Some(crate::ask(node.text_range(), Want::PartialEqualityMethod)),
            )
        } else {
            let condition = ast::LetExpr::cast(node.clone())?;
            let kind = match condition.pat()? {
                ast::Pat::SlicePat(slice) if slice.pats().next().is_none() => {
                    CollectionUse::EmptyArrayComparison
                },
                ast::Pat::LiteralPat(lit) => {
                    empty(ast::Expr::Literal(lit.literal()?), Borrowing::Direct)?
                },
                _ => return None,
            };
            (condition.expr()?, kind, None)
        };
        Some(Self {
            range: crate::code_range(node),
            subject: crate::ask(subject.syntax().text_range(), Want::CollectionUse(kind)),
            equality_method,
        })
    }

    pub fn asks(self) -> impl Iterator<Item = Ask> {
        std::iter::once(self.subject).chain(self.equality_method)
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        self.asks()
            .all(|ask| facts.holds(ask.span, ask.want))
            .then_some(Candidate {
                range: self.range,
                lint: &LINT,
                message: "comparison to an empty collection",
            })
    }
}

#[derive(Clone, Copy)]
enum Borrowing {
    Direct,
    PeelReferences,
}

#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "Only literal syntax can denote an empty comparison operand"
)]
fn empty(expression: ast::Expr, borrowing: Borrowing) -> Option<CollectionUse> {
    let mut expr = ungroup(expression)?;
    while matches!(borrowing, Borrowing::PeelReferences)
        && let ast::Expr::RefExpr(reference) = expr
    {
        expr = ungroup(reference.expr()?)?;
    }
    match expr {
        ast::Expr::ArrayExpr(array) => match array.kind() {
            ast::ArrayExprKind::ElementList(mut elements) => elements
                .next()
                .is_none()
                .then_some(CollectionUse::EmptyArrayComparison),
            ast::ArrayExprKind::Repeat { .. } => None,
        },
        ast::Expr::Literal(literal) => {
            let ast::LiteralKind::String(string) = literal.kind() else {
                return None;
            };
            string
                .value()
                .is_ok_and(|value| value.is_empty())
                .then_some(CollectionUse::EmptyStringComparison)
        },
        _ => None,
    }
}

#[cfg(test)]
#[path = "tests/comparison_to_empty.rs"]
mod tests;
