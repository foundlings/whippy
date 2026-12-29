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

enum Proof {
    WrittenScalar,
    PathIdentity(TextRange),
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
        let proof = match (lhs, rhs) {
            (Expr::PathExpr(lhs), Expr::PathExpr(rhs))
                if same_spelling(&lhs.path()?, &rhs.path()?) =>
            {
                Proof::PathIdentity(node.text_range())
            },
            (Expr::Literal(lhs), Expr::Literal(rhs)) if same_scalar(&lhs, &rhs, operator) => {
                Proof::WrittenScalar
            },
            _ => return None,
        };
        Some(Self {
            range: code_range(node),
            proof,
        })
    }

    #[must_use]
    pub fn ask(&self) -> Option<Ask> {
        match self.proof {
            Proof::WrittenScalar => None,
            Proof::PathIdentity(expression) => Some(ask(expression, Want::SamePrimitiveOperands)),
        }
    }

    #[must_use]
    pub fn check(&self, facts: Option<&Facts>) -> Option<Candidate> {
        if let Some(asked) = self.ask()
            && !facts?.holds(asked.span, asked.want)
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "this operation has equal operands",
        })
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
