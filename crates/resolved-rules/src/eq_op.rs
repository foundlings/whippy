use crate::{ask, code_range, operator_value::strip};
use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode, SyntaxToken, TextRange, ast,
    ast::{ArithOp, BinaryOp, Expr, HasAttrs},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::eq_op",
    groups: &["clippy::all", "clippy::correctness", "clippy::default"],
    default: whippy_levels::Level::Deny,
};

#[path = "equal_assertions.rs"]
mod assertions;
pub use assertions::Assertions;

enum Proof {
    Assertion(TextRange, assertions::Assertion),
    WrittenScalar,
    Resolved(TextRange),
}

pub struct Operation {
    pub range: TextRange,
    proof: Proof,
}

impl Operation {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let binary = ast::BinExpr::cast(node.clone())?;
        let operator = binary.op_kind()?;
        match operator {
            BinaryOp::CmpOp(_)
            | BinaryOp::LogicOp(_)
            | BinaryOp::ArithOp(
                ArithOp::Sub | ArithOp::Div | ArithOp::BitAnd | ArithOp::BitOr | ArithOp::BitXor,
            ) => {},
            BinaryOp::Assignment { .. }
            | BinaryOp::ArithOp(
                ArithOp::Add | ArithOp::Mul | ArithOp::Rem | ArithOp::Shl | ArithOp::Shr,
            ) => return None,
        }
        if in_test_function(node) {
            return None;
        }
        let lhs = strip(binary.lhs()?)?;
        let rhs = strip(binary.rhs()?)?;
        let proof = match (&lhs, &rhs) {
            (Expr::Literal(lhs), Expr::Literal(rhs)) if same_scalar(lhs, rhs, operator) => {
                Proof::WrittenScalar
            },
            _ if plausible(&lhs, &rhs, 8) => Proof::Resolved(node.text_range()),
            _ => return None,
        };
        let outer = node
            .ancestors()
            .skip(1)
            .take_while(|ancestor| ast::ParenExpr::can_cast(ancestor.kind()))
            .last();
        let range = outer.as_ref().map_or_else(|| code_range(node), code_range);
        Some(Self { range, proof })
    }

    #[must_use]
    pub fn ask(&self) -> Option<Ask> {
        match self.proof {
            Proof::WrittenScalar => None,
            Proof::Assertion(expression, _) | Proof::Resolved(expression) => {
                Some(ask(expression, Want::EqualWrittenOperands))
            },
        }
    }

    #[must_use]
    pub fn check(&self, facts: Option<&Facts>) -> Option<Candidate> {
        let message = match self.proof {
            Proof::Assertion(call, site) => {
                let query = ask(call, Want::EqualWrittenOperands);
                let whippy_evidence::Answer::Spans(found) =
                    facts?.answer(query.span, query.want)?
                else {
                    return None;
                };
                if !found.contains(&site.bang) {
                    return None;
                }
                site.message
            },
            Proof::Resolved(range) => {
                let query = ask(range, Want::EqualWrittenOperands);
                if !facts?.holds(query.span, query.want) {
                    return None;
                }
                "this operation has equal operands"
            },
            Proof::WrittenScalar => "this operation has equal operands",
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message,
        })
    }
}

fn numeric_shape(value: &Expr) -> bool {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Other operands lack a supported numeric syntax shape"
    )]
    match value {
        Expr::Literal(value) => matches!(value.kind(), ast::LiteralKind::IntNumber(_)),
        Expr::BinExpr(value) => matches!(value.op_kind(), Some(BinaryOp::ArithOp(_))),
        Expr::PrefixExpr(value) => value.op_kind() == Some(ast::UnaryOp::Neg),
        Expr::CastExpr(_) => true,
        _ => false,
    }
}

fn plausible(lhs: &Expr, rhs: &Expr, budget: u8) -> bool {
    let Some(next) = budget.checked_sub(1) else {
        return false;
    };
    match (lhs, rhs) {
        (Expr::PathExpr(lhs), Expr::PathExpr(rhs)) => lhs
            .path()
            .zip(rhs.path())
            .is_some_and(|(lhs, rhs)| same_spelling(&lhs, &rhs)),
        (Expr::FieldExpr(lhs), Expr::FieldExpr(rhs)) => {
            lhs.name_ref()
                .zip(rhs.name_ref())
                .is_some_and(|(lhs, rhs)| lhs.text() == rhs.text())
                && lhs
                    .expr()
                    .and_then(strip)
                    .zip(rhs.expr().and_then(strip))
                    .is_some_and(|(lhs, rhs)| plausible(&lhs, &rhs, next))
        },
        (Expr::BinExpr(lhs), Expr::BinExpr(rhs))
            if matches!(
                (lhs.op_kind(), rhs.op_kind()),
                (Some(BinaryOp::CmpOp(_)), Some(BinaryOp::CmpOp(_)))
            ) =>
        {
            lhs.lhs()
                .and_then(strip)
                .zip(rhs.lhs().and_then(strip))
                .is_some_and(|(lhs, rhs)| plausible(&lhs, &rhs, next))
                || lhs
                    .lhs()
                    .and_then(strip)
                    .zip(rhs.rhs().and_then(strip))
                    .is_some_and(|(lhs, rhs)| plausible(&lhs, &rhs, next))
        },
        (Expr::ArrayExpr(_), Expr::ArrayExpr(_)) | (Expr::TupleExpr(_), Expr::TupleExpr(_)) => true,
        _ => numeric_shape(lhs) && numeric_shape(rhs),
    }
}

fn scalar_token(literal: &ast::Literal) -> Option<SyntaxToken> {
    literal
        .syntax()
        .children_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .find(|token| !token.kind().is_trivia())
}

fn same_scalar(lhs: &ast::Literal, rhs: &ast::Literal, operator: BinaryOp) -> bool {
    let Some((lhs, rhs)) = scalar_token(lhs).zip(scalar_token(rhs)) else {
        return false;
    };
    if lhs.kind() != rhs.kind() || lhs.text() != rhs.text() {
        return false;
    }
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only scalar literal tokens can prove equal written operands"
    )]
    match lhs.kind() {
        SyntaxKind::INT_NUMBER => !matches!(operator, BinaryOp::LogicOp(_)),
        SyntaxKind::FLOAT_NUMBER => matches!(
            operator,
            BinaryOp::CmpOp(_) | BinaryOp::ArithOp(ArithOp::Sub | ArithOp::Div)
        ),
        SyntaxKind::TRUE_KW | SyntaxKind::FALSE_KW => matches!(
            operator,
            BinaryOp::CmpOp(_)
                | BinaryOp::LogicOp(_)
                | BinaryOp::ArithOp(ArithOp::BitAnd | ArithOp::BitOr | ArithOp::BitXor)
        ),
        SyntaxKind::STRING => matches!(operator, BinaryOp::CmpOp(_)),
        _ => false,
    }
}

fn same_spelling(lhs: &ast::Path, rhs: &ast::Path) -> bool {
    let tokens = |path: &ast::Path| {
        path.syntax()
            .descendants_with_tokens()
            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
            .filter(|token| !token.kind().is_trivia())
    };
    let mut right = tokens(rhs);
    tokens(lhs).all(|left| {
        right
            .next()
            .is_some_and(|right| left.kind() == right.kind() && left.text() == right.text())
    }) && right.next().is_none()
}

fn in_test_function(node: &SyntaxNode) -> bool {
    node.ancestors()
        .filter_map(ast::Fn::cast)
        .flat_map(|function| function.attrs())
        .filter_map(|attr| attr.path()?.segment()?.name_ref())
        .any(|name| name.text() == "test")
}

#[cfg(test)]
#[path = "tests/eq_op.rs"]
mod tests;
