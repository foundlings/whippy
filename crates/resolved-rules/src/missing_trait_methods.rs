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
    header: TextRange,
    version: crate::written_msrv::Msrv,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let implementation = ast::Impl::cast(node.clone())?;
        implementation.trait_()?;
        Some(Self {
            range: implementation.syntax().text_range(),
            header: TextRange::new(
                implementation
                    .unsafe_token()
                    .or_else(|| implementation.impl_token())?
                    .text_range()
                    .start(),
                implementation.self_ty()?.syntax().text_range().end(),
            ),
            version: crate::written_msrv::inherited(node)?,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        ask(self.range, Want::MissingTraitMethods)
    }

    #[must_use]
    pub fn check(
        &self,
        facts: &Facts,
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> Vec<(Candidate, String)> {
        let question = self.question();
        let Some(Answer::MissingTraitMethods(methods)) = facts.answer(question.span, question.want)
        else {
            return Vec::new();
        };
        let version = match self.version {
            crate::written_msrv::Msrv::Explicit(a, b) => Some((a, b)),
            crate::written_msrv::Msrv::Unspecified => configured
                .and_then(crate::written_msrv::parse)
                .or_else(|| manifest.map(|(a, b)| (a as u32, b as u32))),
        };
        methods
            .iter()
            .filter(|m| !version.zip(m.since).is_some_and(|(v, min)| v < min))
            .map(|m| {
                let method = &m.name;
                (
                    Candidate {
                        lint: &LINT,
                        range: self.header,
                        message: "trait implementation omits a provided method",
                    },
                    format!("missing trait method provided by default: `{method}`"),
                )
            })
            .collect()
    }
}
