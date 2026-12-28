use ra_ap_syntax::{AstNode, TextRange, ast, ast::BinaryOp};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unit_cmp",
    groups: &["clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

pub struct Site {
    pub range: TextRange,
    operands: [TextRange; 2],
}
impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let binary = ast::BinExpr::cast(node.clone())?;
        if !matches!(binary.op_kind()?, BinaryOp::CmpOp(_)) {
            return None;
        }
        Some(Self {
            range: node.text_range(),
            operands: [
                binary.lhs()?.syntax().text_range(),
                binary.rhs()?.syntax().text_range(),
            ],
        })
    }
    pub fn asks(&self) -> impl Iterator<Item = Ask> + '_ {
        self.operands.iter().map(|range| Ask {
            span: Span {
                start: range.start().into(),
                end: range.end().into(),
            },
            want: Want::Unit,
        })
    }
    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        self.operands
            .iter()
            .any(|range| {
                facts.answer(
                    Span {
                        start: range.start().into(),
                        end: range.end().into(),
                    },
                    Want::Unit,
                ) == Some(&Answer::Holds(true))
            })
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "comparison of unit values is constant",
            })
    }
}

#[cfg(test)]
#[path = "tests/unit_cmp.rs"]
mod tests;
