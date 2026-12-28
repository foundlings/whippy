use crate::written_types::{Path, Standard, direct_collection_position, exported, only_argument};
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::box_collection",
    groups: &["clippy::perf", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    boxed: Path,
    collection: Path,
}

impl Site {
    #[must_use]
    pub fn lower(ty: &ast::Type) -> Option<Self> {
        let ast::Type::PathType(_) = ty else {
            return None;
        };
        let collection = Path::lower(&only_argument(ty)?, Standard::Collection)?;
        let boxed = Path::lower(ty, Standard::Box)?;
        let node = ty.syntax();
        (direct_collection_position(node, false) && !exported(node)).then_some(Self {
            range: node.text_range(),
            boxed,
            collection,
        })
    }

    pub fn questions(&self, renames: &[(String, String)]) -> impl Iterator<Item = Ask> {
        [self.boxed.question(), self.collection.question()]
            .into_iter()
            .filter(move |_| self.boxed.may_match(renames) && self.collection.may_match(renames))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        self.boxed.resolves(facts).then_some(())?;
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: match self.collection.collection(facts)? {
                "Vec" => {
                    "you seem to be trying to use `Box<Vec<..>>`. Consider using just `Vec<..>`"
                },
                "String" => {
                    "you seem to be trying to use `Box<String>`. Consider using just `String`"
                },
                _ => {
                    "you seem to be trying to box a collection. Consider using the collection directly"
                },
            },
        })
    }
}

#[cfg(test)]
#[path = "tests/box_collection.rs"]
mod tests;
