use crate::written_types::{Path, Standard, direct_collection_position, exported, only_argument};
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::rc_buffer",
    groups: &["clippy::perf"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    wrapper: Path,
    buffer: Path,
}

impl Site {
    #[must_use]
    pub fn lower(ty: &ast::Type) -> Option<Self> {
        let ast::Type::PathType(_) = ty else {
            return None;
        };
        let buffer = only_argument(ty)?;
        let wrapper = Path::lower(ty, Standard::RefCounted)?;
        let buffer_path = Path::lower(&buffer, Standard::Buffer)?;
        let node = ty.syntax();
        let nested = node.ancestors().skip(1).any(|parent| {
            ast::GenericArg::can_cast(parent.kind())
                || ast::Type::can_cast(parent.kind())
        });
        let trait_signature = node.ancestors().any(|parent| {
            ast::Trait::can_cast(parent.kind())
                || ast::Impl::cast(parent.clone()).is_some_and(|item| item.trait_().is_some())
        });
        (!nested
            && !trait_signature
            && direct_collection_position(node, false)
            && !exported(node))
            .then_some(Self {
            range: node.text_range(),
            wrapper,
            buffer: buffer_path,
        })
    }

    pub fn questions(&self, renames: &[(String, String)]) -> impl Iterator<Item = Ask> {
        [self.wrapper.question(), self.buffer.question()]
            .into_iter()
            .filter(move |_| {
                self.wrapper.may_match(renames) && self.buffer.may_match(renames)
            })
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if !self.wrapper.resolves(facts) || !self.buffer.resolves(facts) {
            return None;
        }
        let wrapper = self.wrapper.collection(facts)?;
        self.buffer.collection(facts)?;
        let message = match wrapper {
            "Rc" => "usage of `Rc<T>` when `T` is a buffer type",
            "Arc" => "usage of `Arc<T>` when `T` is a buffer type",
            _ => return None,
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message,
        })
    }
}

#[cfg(test)]
#[path = "tests/rc_buffer.rs"]
mod tests;
