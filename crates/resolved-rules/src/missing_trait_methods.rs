//! Reports provided trait methods omitted by a written trait implementation.
use crate::ask;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::missing_trait_methods",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let implementation = ast::Impl::cast(node.clone())?;
        implementation.trait_()?;
        Some(Self {
            range: implementation.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        ask(self.range, Want::MissingTraitMethods)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Vec<(Candidate, String)> {
        let question = self.question();
        let Some(Answer::MissingTraitMethods(methods)) =
            facts.answer(question.span, question.want)
        else {
            return Vec::new();
        };
        methods
            .iter()
            .map(|method| {
                (
                    Candidate {
                        lint: &LINT,
                        range: self.range,
                        message: "trait implementation omits a provided method",
                    },
                    format!("missing trait method provided by default: `{method}`"),
                )
            })
            .collect()
    }
}
