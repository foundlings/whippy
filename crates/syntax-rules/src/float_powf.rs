use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasArgList},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, PowerExponent, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::suboptimal_flops",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !ast::MethodCallExpr::can_cast(node.kind()) {
            return None;
        }
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if call.name_ref()?.text() != "powf" || call.arg_list()?.args().count() != 1 {
            return None;
        }
        Some(Self {
            range: node.text_range(),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: Span {
                start: self.range.start().into(),
                end: self.range.end().into(),
            },
            want: Want::FloatPower,
        }
    }

    pub fn check(&self, facts: &Facts) -> impl Iterator<Item = Candidate> {
        let ask = self.question();
        let messages = if let Some(Answer::FloatPower(findings)) = facts.answer(ask.span, ask.want)
        {
            [
                findings.base.map(|_| {
                    (
                        &LINT,
                        "exponent for bases 2 and e can be computed more accurately",
                    )
                }),
                findings.exponent.map(|exponent| match exponent {
                    PowerExponent::SquareRoot => (
                        &LINT,
                        "square-root of a number can be computed more efficiently and accurately",
                    ),
                    PowerExponent::CubeRoot => (
                        &crate::imprecise_flops::LINT,
                        "cube-root of a number can be computed more accurately",
                    ),
                    PowerExponent::Integer => (
                        &LINT,
                        "exponentiation with integer powers can be computed more efficiently",
                    ),
                }),
            ]
        } else {
            [None, None]
        };
        messages
            .into_iter()
            .flatten()
            .map(|(lint, message)| Candidate {
                lint,
                range: self.range,
                message,
            })
    }
}
