use crate::written_types::{Path, Standard, direct_collection_position, exported, only_argument};
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::vec_box",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    vector: Path,
    boxed: Path,
    payload: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(ty: &ast::Type) -> Option<Self> {
        let ast::Type::PathType(_) = ty else {
            return None;
        };
        let boxed = only_argument(ty)?;
        let payload = only_argument(&boxed)?;
        let vector = Path::lower(ty, Standard::Vec)?;
        let boxed = Path::lower(&boxed, Standard::Box)?;
        let node = ty.syntax();
        (direct_collection_position(node, false) && !exported(node)).then_some(Self {
            range: node.text_range(),
            vector,
            boxed,
            payload: crate::ask(
                payload.syntax().text_range(),
                Want::WrittenTypeSmallerThan(4096),
            ),
        })
    }

    pub fn questions(&self, renames: &[(String, String)]) -> impl Iterator<Item = Ask> {
        [self.vector.question(), self.boxed.question(), self.payload]
            .into_iter()
            .filter(move |_| self.vector.may_match(renames) && self.boxed.may_match(renames))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (self.vector.resolves(facts)
            && self.boxed.resolves(facts)
            && facts.holds(self.payload.span, self.payload.want))
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "`Vec<T>` is already on the heap, the boxing is unnecessary",
        })
    }
}

#[cfg(test)]
#[path = "tests/vec_box.rs"]
mod tests;
