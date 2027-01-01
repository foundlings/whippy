use crate::{assignment_sequence::const_context, msrv::{self, Msrv}};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast::{self, ArithOp, BinaryOp}};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, FloatAngle, Span, Want};

pub struct Site { pub range: TextRange, requirement: Requirement }

enum Requirement { Runtime, Const(Msrv) }

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let expression = ast::BinExpr::cast(node.clone())?;
        if expression.op_kind() != Some(BinaryOp::ArithOp(ArithOp::Div)) {
            return None;
        }
        let ast::Expr::BinExpr(product) = expression.lhs()? else { return None; };
        if product.op_kind() != Some(BinaryOp::ArithOp(ArithOp::Mul)) { return None; }
        let requirement = if const_context(node) {
            Requirement::Const(msrv::inherited(node)?)
        } else { Requirement::Runtime };
        Some(Self { range: node.text_range(), requirement })
    }

    #[must_use]
    pub fn available(&self, configured: Option<&str>, manifest: Option<(u64, u64)>) -> bool {
        match self.requirement {
            Requirement::Runtime => true,
            Requirement::Const(Msrv::Explicit(major, minor)) => (major, minor) >= (1, 85),
            Requirement::Const(Msrv::Unspecified) => configured
                .map_or_else(|| manifest.is_none_or(|version| version >= (1, 85)),
                    |version| msrv::parse(version).is_some_and(|version| version >= (1, 85))),
        }
    }

    pub fn question(&self) -> Ask {
        Ask {
            span: Span { start: self.range.start().into(), end: self.range.end().into() },
            want: Want::FloatAngle,
        }
    }

    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let Answer::FloatAngle(angle) = facts.answer(self.question().span, Want::FloatAngle)? else {
            return None;
        };
        Some(Candidate {
            lint: &crate::float_powf::LINT,
            range: self.range,
            message: match angle {
                FloatAngle::Degrees => "conversion to degrees can be done more accurately",
                FloatAngle::Radians => "conversion to radians can be done more accurately",
            },
        })
    }
}
