use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};

#[derive(Clone, Copy)]
pub struct Site {
    ask: Ask,
}

impl Site {
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let function = ast::Fn::cast(node.clone())?;
        let name = function.name()?;
        Some(Self {
            ask: Ask {
                span: span(name.syntax().text_range()),
                want: Want::PrintedRawPointerOperations,
            },
        })
    }

    #[must_use]
    pub fn range(&self) -> TextRange {
        TextRange::new(self.ask.span.start.into(), self.ask.span.end.into())
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        self.ask
    }

    #[must_use]
    pub fn candidates(&self, facts: &Facts) -> Vec<Candidate> {
        let Some(Answer::Spans(spans)) = facts.answer(self.ask.span, self.ask.want) else {
            return Vec::new();
        };
        spans
            .into_iter()
            .map(|span| Candidate {
                lint: &super::not_unsafe_ptr_arg_deref::LINT,
                range: TextRange::new(span.start.into(), span.end.into()),
                message: "this public function might dereference a raw pointer but is not marked `unsafe`",
            })
            .collect()
    }
}

fn span(range: TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}
