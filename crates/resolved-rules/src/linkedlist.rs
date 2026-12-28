use crate::written_types::{Path, Standard, direct_collection_position, exported, only_argument};
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::linkedlist",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    list: Path,
}

impl Site {
    #[must_use]
    pub fn lower(ty: &ast::Type) -> Option<Self> {
        let ast::Type::PathType(_) = ty else {
            return None;
        };
        only_argument(ty)?;
        let list = Path::lower(ty, Standard::LinkedList)?;
        let node = ty.syntax();
        (direct_collection_position(node, true) && !exported(node)).then_some(Self {
            range: node.text_range(),
            list,
        })
    }

    #[must_use]
    pub fn question(&self, renames: &[(String, String)]) -> Option<Ask> {
        self.list.may_match(renames).then(|| self.list.question())
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        self.list.resolves(facts)
        .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "you seem to be using a `LinkedList`! Perhaps you meant some other data structure?",
            })
    }
}

#[cfg(test)]
#[path = "tests/linkedlist.rs"]
mod tests;
