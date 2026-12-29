//! Connect written if expressions to resolved collection pop-if evidence.
use crate::{code_range, written_msrv::Msrv};
use ra_ap_syntax::{AstNode, TextRange, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, ManualPopIf, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_pop_if",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    local_msrv: Option<Msrv>,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let branch = ast::IfExpr::cast(node.clone())?;
        branch.else_branch().is_none().then_some(Self {
            range: code_range(branch.syntax()),
            local_msrv: crate::written_msrv::inherited(branch.syntax()),
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        Ask {
            span: Span {
                start: self.range.start().into(),
                end: self.range.end().into(),
            },
            want: Want::ManualPopIf,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        self.check_with_msrv(facts, None)
    }

    #[must_use]
    pub fn check_with_msrv(&self, facts: &Facts, configured: Option<&str>) -> Option<Candidate> {
        let Answer::ManualPopIf(Some(kind)) = facts.answer(self.ask().span, Want::ManualPopIf)?
        else {
            return None;
        };
        if !supports(*kind, self.local_msrv?, configured) {
            return None;
        }
        let message = match kind {
            ManualPopIf::Vec => "manual implementation of `Vec::pop_if`",
            ManualPopIf::VecDequeBack => "manual implementation of `VecDeque::pop_back_if`",
            ManualPopIf::VecDequeFront => "manual implementation of `VecDeque::pop_front_if`",
            ManualPopIf::BinaryHeap => "manual implementation of `BinaryHeap::pop_if`",
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message,
        })
    }
}

fn supports(kind: ManualPopIf, local: Msrv, configured: Option<&str>) -> bool {
    let minimum = match kind {
        ManualPopIf::Vec => (1, 86),
        ManualPopIf::VecDequeBack | ManualPopIf::VecDequeFront => (1, 93),
        ManualPopIf::BinaryHeap => return true,
    };
    let version = match local {
        Msrv::Explicit(major, minor) => (major, minor),
        Msrv::Unspecified => match configured {
            Some(value) => {
                let Some(version) = crate::written_msrv::parse(value) else {
                    return false;
                };
                version
            },
            None => return true,
        },
    };
    version >= minimum
}

#[cfg(test)]
#[path = "tests/manual_pop_if.rs"]
mod tests;
