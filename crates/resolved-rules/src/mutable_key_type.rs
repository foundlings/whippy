use crate::written_types::{Path, Standard};
use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasGenericArgs},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::mutable_key_type",
    groups: &["clippy::suspicious", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    collection: Path,
    mutable_paths: Vec<Path>,
}

impl Site {
    #[must_use]
    pub fn lower(ty: &ast::Type) -> Option<Self> {
        let collection = Path::lower(ty, Standard::KeyCollection)?;
        let ast::Type::PathType(path) = ty else {
            return None;
        };
        let first = path
            .path()?
            .segment()?
            .generic_arg_list()?
            .generic_args()
            .next()?;
        let ast::GenericArg::TypeArg(key) = first else {
            return None;
        };
        if key
            .ty()?
            .syntax()
            .descendants()
            .any(|node| ast::PtrType::can_cast(node.kind()))
        {
            return None;
        }
        let key_ty = key.ty()?;
        let wrappers = ty
            .syntax()
            .ancestors()
            .filter_map(ast::Type::cast)
            .filter(|ancestor| ancestor.syntax().text_range() != ty.syntax().text_range())
            .collect::<Vec<_>>();
        if wrappers
            .iter()
            .any(|ancestor| !matches!(ancestor, ast::Type::RefType(_) | ast::Type::ParenType(_)))
        {
            return None;
        }
        let range = wrappers.last().map_or(ty.syntax().text_range(), |outer| {
            outer.syntax().text_range()
        });
        let mutable_paths = std::iter::once(key_ty.clone())
            .chain(key_ty.syntax().descendants().filter_map(ast::Type::cast))
            .filter_map(|nested| Path::lower(&nested, Standard::InteriorMutable))
            .collect::<Vec<_>>();
        (!mutable_paths.is_empty()).then_some(Self {
            range,
            collection,
            mutable_paths,
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        std::iter::once(self.collection.question())
            .chain(self.mutable_paths.iter().map(Path::question))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (self.collection.resolves(facts)
            && self.mutable_paths.iter().any(|path| path.resolves(facts)))
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "this collection uses a key with interior mutability",
        })
    }
}

#[cfg(test)]
#[path = "tests/mutable_key_type.rs"]
mod tests;
