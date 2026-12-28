use crate::written_types::{Path, Standard, only_argument, direct_collection_position};
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::option_option",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    outer: Path,
    inner: Path,
}

impl Site {
    #[must_use]
    pub fn lower(ty: &ast::Type) -> Option<Self> {
        let ast::Type::PathType(_) = ty else {
            return None;
        };
        let inner = Path::lower(&only_argument(ty)?, Standard::Option)?;
        let outer = Path::lower(ty, Standard::Option)?;
        direct_collection_position(ty.syntax(), false).then_some(Self {
            range: ty.syntax().text_range(),
            outer,
            inner,
        })
    }

    pub fn questions(&self, renames: &[(String, String)]) -> impl Iterator<Item = Ask> {
        let possible = self.outer.may_match(renames) && self.inner.may_match(renames);
        [&self.outer, &self.inner]
            .into_iter()
            .filter(move |_| possible)
            .map(Path::question)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (self.outer.resolves(facts) && self.inner.resolves(facts)).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "use of `Option<Option<T>>`",
        })
    }
}

#[cfg(test)]
#[path = "tests/option_option.rs"]
mod tests;
