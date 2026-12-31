use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::multiple_unsafe_ops_per_block",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    ask: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let block = ast::BlockExpr::cast(node.clone())?;
        let keyword = block.unsafe_token()?;
        Some(Self {
            range: TextRange::new(keyword.text_range().start(), node.text_range().end()),
            ask: Ask {
                span: Span {
                    start: node.text_range().start().into(),
                    end: node.text_range().end().into(),
                },
                want: Want::UnsafeOperations,
            },
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        self.ask
    }

    #[must_use]
    pub fn candidate(self, facts: &Facts) -> Option<(Candidate, usize)> {
        let Some(Answer::UnsafeOperations(count)) = facts.answer(self.ask.span, self.ask.want)
        else {
            return None;
        };
        (*count > 1).then_some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "unsafe block contains multiple unsafe operations",
            },
            *count,
        ))
    }
}
