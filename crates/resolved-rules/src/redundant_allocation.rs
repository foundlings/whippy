use crate::written_types::{Path, Standard, only_argument};
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::Facts;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::redundant_allocation",
    groups: &["clippy::perf", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    outer: Path,
    inner: Path,
}

impl Site {
    #[must_use]
    pub fn lower(ty: &ast::Type) -> Option<Self> {
        let inner_ty = only_argument(ty)?;
        let payload = only_argument(&inner_ty)?;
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
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = whippy_evidence::Ask> {
        [self.outer.question(), self.inner.question()].into_iter()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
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
