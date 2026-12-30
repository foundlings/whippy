use crate::{assignment_sequence::const_context, tail_position::outer_parentheses};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, ArithOp, BinaryOp},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, Want};

pub struct Site {
    pub range: TextRange,
    call: Span,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !ast::MethodCallExpr::can_cast(node.kind()) {
            return None;
        }
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if call.name_ref()?.text() != "powi" || const_context(node) {
            return None;
        }
        let parent = ast::BinExpr::cast(outer_parentheses(node).parent()?)?;
        if !matches!(
            parent.op_kind()?,
            BinaryOp::ArithOp(ArithOp::Add | ArithOp::Sub)
        ) {
            return None;
        }
        let call = node.text_range();
        Some(Self {
            range: outer_parentheses(parent.syntax()).text_range(),
            call: Span {
                start: call.start().into(),
                end: call.end().into(),
            },
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: self.call,
            want: Want::FloatPowiAddend,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ask = self.question();
        facts.holds(ask.span, ask.want).then_some(Candidate {
            lint: &crate::float_powf::LINT,
            range: self.range,
            message: "multiply and add expressions can be calculated more efficiently and accurately",
        })
    }
}
