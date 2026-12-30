use crate::{
    assignment_sequence::const_context,
    msrv::{self, Msrv},
    tail_position::unparenthesized,
};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, ArithOp, BinaryOp},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, Want};

pub struct Site {
    pub range: TextRange,
    expression: Span,
    requirement: Requirement,
}

enum Requirement {
    Runtime,
    Const(Msrv),
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !ast::BinExpr::can_cast(node.kind()) {
            return None;
        }
        let expression = ast::BinExpr::cast(node.clone())?;
        let product = |operand: ast::Expr| {
            let Some(ast::Expr::BinExpr(operand)) = unparenthesized(operand) else {
                return false;
            };
            operand.op_kind() == Some(BinaryOp::ArithOp(ArithOp::Mul))
        };
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only addition and subtraction can use fused multiply-add"
        )]
        let eligible = match expression.op_kind()? {
            BinaryOp::ArithOp(ArithOp::Add | ArithOp::Sub) => {
                expression.rhs().is_some_and(product) || expression.lhs().is_some_and(product)
            },
            BinaryOp::Assignment {
                op: Some(ArithOp::Add | ArithOp::Sub),
            } => expression.rhs().is_some_and(product),
            _ => false,
        };
        if !eligible {
            return None;
        }
        let range = node
            .ancestors()
            .take_while(|ancestor| ancestor == node || ast::ParenExpr::can_cast(ancestor.kind()))
            .last()?
            .text_range();
        let inner = node.text_range();
        let requirement = if const_context(node) {
            Requirement::Const(msrv::inherited(node)?)
        } else {
            Requirement::Runtime
        };
        Some(Self {
            range,
            expression: Span {
                start: inner.start().into(),
                end: inner.end().into(),
            },
            requirement,
        })
    }

    #[must_use]
    pub fn available(&self, configured: Option<&str>, manifest: Option<(u64, u64)>) -> bool {
        match self.requirement {
            Requirement::Runtime => true,
            Requirement::Const(Msrv::Explicit(major, minor)) => (major, minor) >= (1, 94),
            Requirement::Const(Msrv::Unspecified) => {
                if let Some(configured) = configured {
                    msrv::parse(configured).is_some_and(|version| version >= (1, 94))
                } else {
                    manifest.is_none_or(|version| version >= (1, 94))
                }
            },
        }
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: self.expression,
            want: Want::FloatMulAdd,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ask = self.question();
        facts.holds(ask.span, ask.want).then_some(Candidate {
            lint: &crate::float_powf::LINT,
            range: self.range,
            message: "multiply and add expressions may be calculated more efficiently and accurately",
        })
    }
}
