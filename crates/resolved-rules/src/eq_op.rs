use crate::{ask, code_range};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{ArithOp, BinaryOp, Expr, HasAttrs},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::eq_op",
    groups: &["clippy::all", "clippy::correctness", "clippy::default"],
    default: whippy_levels::Level::Deny,
};

pub struct Operation {
    pub range: TextRange,
    expression: TextRange,
}

impl Operation {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let binary = ast::BinExpr::cast(node.clone())?;
        match binary.op_kind()? {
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
        let lhs = path(binary.lhs()?)?;
        let rhs = path(binary.rhs()?)?;
        if !same_spelling(&lhs, &rhs) || in_test_function(node) {
            return None;
        }
        Some(Self {
            range: code_range(node),
            expression: node.text_range(),
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        ask(self.expression, Want::SamePrimitiveOperands)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let asked = self.ask();
        facts.holds(asked.span, asked.want).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "this operation has equal operands",
        })
    }
}

fn path(mut expression: Expr) -> Option<ast::Path> {
    while let Expr::ParenExpr(paren) = expression {
        expression = paren.expr()?;
    }
    let Expr::PathExpr(path) = expression else {
        return None;
    };
    path.path()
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
