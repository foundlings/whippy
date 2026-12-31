use crate::{code_range, span};
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, Origin, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iter_over_hash_type",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    iterable: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(loop_: &ast::ForExpr) -> Option<Self> {
        Some(Self {
            range: code_range(loop_.syntax()),
            iterable: loop_.iterable()?.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn ask(&self) -> whippy_evidence::Ask {
        crate::ask(self.iterable, Want::Type)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let mut ty = facts.type_of(span(self.iterable))?;
        while let Type::Reference(inner) = ty {
            ty = inner;
        }
        let Type::Adt {
            origin: Origin::Builtin,
            path,
            ..
        } = ty
        else {
            return None;
        };
        let paths = [
            "collections::hash::map::HashMap",
            "collections::hash::set::HashSet",
            "collections::hash::map::Keys",
            "collections::hash::map::Values",
            "collections::hash::map::ValuesMut",
            "collections::hash::map::Iter",
            "collections::hash::map::IterMut",
            "collections::hash::map::Drain",
            "collections::hash::set::Iter",
            "collections::hash::set::Drain",
        ];
        paths.contains(&path.as_str()).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "iteration over unordered hash-based type",
        })
    }
}

#[cfg(test)]
#[path = "tests/iter_over_hash_type.rs"]
mod tests;
