use crate::ask;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::map_err_ignore",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

#[derive(Clone, Copy)]
pub struct Mapping {
    pub range: TextRange,
}

impl Mapping {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            if call.name_ref()?.text() != "map_err" {
                return None;
            }
        } else {
            let call = ast::MacroCall::cast(node.clone())?;
            if call.path()?.segment()?.name_ref()?.text() != "println"
                || !call
                    .token_tree()?
                    .syntax()
                    .descendants_with_tokens()
                    .any(|element| {
                        element
                            .as_token()
                            .is_some_and(|token| token.text() == "map_err")
                    })
            {
                return None;
            }
        }
        Some(Self {
            range: node.text_range(),
        })
    }

    #[must_use]
    pub fn question(self) -> Ask {
        ask(self.range, Want::IgnoredErrors)
    }

    pub fn check(self, facts: &Facts) -> impl Iterator<Item = Candidate> {
        let question = self.question();
        let spans = match facts.answer(question.span, question.want) {
            Some(Answer::Spans(spans)) => spans.as_slice(),
            _ => &[],
        };
        spans
            .iter()
            .map(|span| TextRange::new(span.start.into(), span.end.into()))
            .filter(move |range| self.range.contains_range(*range))
            .map(|range| Candidate {
                lint: &LINT,
                range,
                message: "map_err discards the original error",
            })
    }
}
