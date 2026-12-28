use crate::written_types::{Path, Standard, only_argument, shared_reference};
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::ref_option_ref",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    option: Path,
}

impl Site {
    #[must_use]
    pub fn lower(ty: &ast::Type) -> Option<Self> {
        let ast::Type::RefType(_) = ty else {
            return None;
        };
        let option = shared_reference(ty)?;
        shared_reference(&only_argument(&option)?)?;
        Some(Self {
            range: ty.syntax().text_range(),
            option: Path::lower(&option, Standard::Option)?,
        })
    }

    #[must_use]
    pub fn question(&self, renames: &[(String, String)]) -> Option<Ask> {
        self.option
            .may_match(renames)
            .then(|| self.option.question())
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        self.option.resolves(facts).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "since `&` implements the `Copy` trait, `&Option<&T>` can be simplified to `Option<&T>`",
        })
    }
}

#[cfg(test)]
#[path = "tests/ref_option_ref.rs"]
mod tests;
