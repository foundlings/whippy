use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::inefficient_to_string",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    receiver: String,
    msrv: crate::written_msrv::Msrv,
}

impl Site {
    #[must_use]
    pub fn lower(call: &ast::MethodCallExpr) -> Option<Self> {
        if call.name_ref()?.text() != "to_string" || call.arg_list()?.args().next().is_some() {
            return None;
        }
        Some(Self {
            range: crate::code_range(call.syntax()),
            receiver: call.receiver()?.syntax().text().to_string(),
            msrv: crate::written_msrv::inherited(call.syntax())?,
        })
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        vec![crate::ask(self.range, Want::StringReference)]
    }

    #[must_use]
    pub fn supports_msrv(&self, configured: Option<&str>, manifest: Option<(u64, u64)>) -> bool {
        let version = match self.msrv {
            crate::written_msrv::Msrv::Explicit(major, minor) => {
                Some((u64::from(major), u64::from(minor)))
            },
            crate::written_msrv::Msrv::Unspecified => match configured {
                Some(text) => crate::written_msrv::parse(text)
                    .map(|(major, minor)| (u64::from(major), u64::from(minor))),
                None => manifest,
            },
        };
        version.is_some_and(|version| version < (1, 82))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, String, crate::SourceEdit)> {
        let whippy_evidence::Answer::StringReference(Some(reference)) =
            facts.answer(crate::span(self.range), Want::StringReference)?
        else {
            return None;
        };
        let kind = match reference.kind {
            whippy_evidence::StringKind::Str => "str",
            whippy_evidence::StringKind::String => "std::string::String",
            whippy_evidence::StringKind::CowStr => "std::borrow::Cow<'_, str>",
        };
        let message = format!(
            "calling `to_string` on `{}`",
            "&".repeat(reference.depth) + kind
        );
        let replacement = format!(
            "({}).to_string()",
            "*".repeat(reference.depth.checked_sub(1)?) + &self.receiver
        );
        Some((
            Candidate {
                range: self.range,
                lint: &LINT,
                message: "calling `to_string` on a reference to a string type",
            },
            message,
            crate::SourceEdit {
                range: self.range,
                replacement,
            },
        ))
    }
}
