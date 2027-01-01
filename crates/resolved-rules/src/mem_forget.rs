use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, DropKind, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::mem_forget",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    call: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let call = ast::CallExpr::cast(node.clone())?;
        (call.arg_list()?.args().count() == 1).then_some(Self {
            range: node.text_range(),
            call: node.text_range(),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: Span {
                start: self.call.start().into(),
                end: self.call.end().into(),
            },
            want: Want::ForgottenValue,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let asked = self.question();
        let Some(whippy_evidence::Answer::ForgottenValue(Some(_))) =
            facts.answer(asked.span, asked.want)
        else {
            return None;
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "`mem::forget` usage on a `Drop` type, likely to cause memory leaks",
        })
    }
}
