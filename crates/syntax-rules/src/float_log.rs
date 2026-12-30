use crate::{
    assignment_sequence::const_context,
    tail_position::{outer_parentheses, unparenthesized},
};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, ArithOp, BinaryOp, HasArgList},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, Want};

pub struct Site {
    pub range: TextRange,
    expression: Span,
    kind: Logarithm,
}

#[derive(Clone, Copy)]
enum Logarithm {
    Specialized,
    Division,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let kind = if ast::MethodCallExpr::can_cast(node.kind()) {
            let call = ast::MethodCallExpr::cast(node.clone())?;
            if call.name_ref()?.text() != "log" || call.arg_list()?.args().count() != 1 {
                return None;
            }
            Logarithm::Specialized
        } else if ast::BinExpr::can_cast(node.kind()) {
            let division = ast::BinExpr::cast(node.clone())?;
            if division.op_kind()? != BinaryOp::ArithOp(ArithOp::Div) {
                return None;
            }
            let ast::Expr::MethodCallExpr(left) = unparenthesized(division.lhs()?)? else {
                return None;
            };
            let ast::Expr::MethodCallExpr(right) = unparenthesized(division.rhs()?)? else {
                return None;
            };
            let name = left.name_ref()?;
            if !matches!(name.text(), "ln" | "log2" | "log10" | "log")
                || name.text() != right.name_ref()?.text()
            {
                return None;
            }
            Logarithm::Division
        } else {
            return None;
        };
        if const_context(node) {
            return None;
        }
        let inner = node.text_range();
        Some(Self {
            range: outer_parentheses(node).text_range(),
            expression: Span {
                start: inner.start().into(),
                end: inner.end().into(),
            },
            kind,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: self.expression,
            want: match self.kind {
                Logarithm::Specialized => Want::FloatLogBase,
                Logarithm::Division => Want::FloatLogDivision,
            },
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ask = self.question();
        facts.holds(ask.span, ask.want).then_some(Candidate {
            lint: &crate::float_powf::LINT,
            range: self.range,
            message: match self.kind {
                Logarithm::Specialized => {
                    "logarithm for bases 2, 10 and e can be computed more accurately"
                },
                Logarithm::Division => "log base can be expressed more clearly",
            },
        })
    }
}
