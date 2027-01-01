use crate::{SourceEdit, ask};
use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, ClonedCopyItem, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::cloned_instead_of_copied",
    groups: &["clippy::style", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    name: TextRange,
    local_msrv: Option<(u32, u32)>,
}

impl Site {
    #[must_use]
    pub fn lower(call: &ast::MethodCallExpr) -> Option<Self> {
        if call.name_ref()?.text() != "cloned" || call.arg_list()?.args().next().is_some() {
            return None;
        }
        let local_msrv = match crate::written_msrv::inherited(call.syntax())? {
            crate::written_msrv::Msrv::Explicit(major, minor) => Some((major, minor)),
            crate::written_msrv::Msrv::Unspecified => None,
        };
        Some(Self {
            range: call.syntax().text_range(),
            name: call.name_ref()?.syntax().text_range(),
            local_msrv,
        })
    }

    pub fn ask(&self) -> whippy_evidence::Ask {
        ask(self.range, Want::ClonedCopyItem)
    }

    #[must_use]
    pub fn check(
        &self,
        facts: &Facts,
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> Option<(Candidate, SourceEdit)> {
        let Answer::ClonedCopyItem(Some(kind)) = facts.answer(self.ask().span, Want::ClonedCopyItem)? else {
            return None;
        };
        let minimum = match kind {
            ClonedCopyItem::Option => (1, 35),
            ClonedCopyItem::Iterator => (1, 36),
        };
        let msrv = self.local_msrv.or_else(|| {
            configured
                .and_then(crate::written_msrv::parse)
                .or_else(|| manifest.map(|(major, minor)| (major as u32, minor as u32)))
        });
        if msrv.is_some_and(|version| version < minimum) {
            return None;
        }
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "used `cloned` where `copied` could be used instead",
            },
            SourceEdit {
                range: self.name,
                replacement: "copied".to_owned(),
            },
        ))
    }
}
