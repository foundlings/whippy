use crate::written_types::{Path, Standard, only_argument};
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::redundant_allocation",
    groups: &["clippy::perf", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    outer: Path,
    inner: Path,
    payload_sized: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(ty: &ast::Type) -> Option<Self> {
        let inner_ty = only_argument(ty)?;
        let payload = only_argument(&inner_ty)?;
        let payload_sized = crate::ask(payload.syntax().text_range(), Want::WrittenTypeSized);
        if matches!(
            payload,
            ast::Type::DynTraitType(_) | ast::Type::SliceType(_) | ast::Type::ImplTraitType(_)
        ) || payload.syntax().text() == "str"
        {
            return None;
        }
        let outer = Path::lower(ty, Standard::PointerWrapper)?;
        let inner = Path::lower(&inner_ty, Standard::PointerWrapper)?;
        Some(Self {
            range: ty.syntax().text_range(),
            outer,
            inner,
            payload_sized,
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = whippy_evidence::Ask> {
        [
            self.outer.question(),
            self.inner.question(),
            self.payload_sized,
        ]
        .into_iter()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if !facts.holds(self.payload_sized.span, self.payload_sized.want) {
            return None;
        }
        self.outer.collection(facts)?;
        self.inner.collection(facts)?;
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "nested pointers add a redundant allocation",
        })
    }
}

#[cfg(test)]
#[path = "tests/redundant_allocation.rs"]
mod tests;
