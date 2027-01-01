use crate::written_types::{Path, Standard, direct_collection_position, exported, only_argument, unparen};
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
    payload_text: String,
    allocators: Allocators,
}

enum Allocators {
    Default,
    Explicit(Ask),
    Same(Ask),
}

fn allocator(ty: &ast::Type) -> Option<Option<ast::Type>> {
    let ast::Type::PathType(path) = unparen(ty.clone())? else {
        return None;
    };
    let list = path.path()?.segment()?.generic_arg_list()?;
    let mut arguments = list.generic_args();
    arguments.next()?;
    match arguments.next() {
        None => Some(None),
        Some(ast::GenericArg::TypeArg(argument)) if arguments.next().is_none() => {
            Some(Some(unparen(argument.ty()?)?))
        }
        _ => None,
    }
}

impl Site {
    #[must_use]
    pub fn lower(ty: &ast::Type) -> Option<Self> {
        let ast::Type::PathType(_) = ty else {
            return None;
        };
        let boxed = only_argument(ty)?;
        let payload = only_argument(&boxed)?;
        let vector_allocator = allocator(ty)?;
        let box_allocator = allocator(&boxed)?;
        let allocators = match (vector_allocator, box_allocator) {
            (None, None) => Allocators::Default,
            (Some(left), Some(right)) => Allocators::Same(crate::ask(
                left.syntax().text_range(),
                Want::SameWrittenType(right.syntax().text_range()),
            )),
            (Some(explicit), None) | (None, Some(explicit)) => {
                Allocators::Explicit(crate::ask(
                    explicit.syntax().text_range(),
                    Want::BuiltinTypePath,
                ))
            }
        };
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
            payload_text: payload.syntax().text().to_string(),
            allocators,
        })
    }

    pub fn questions(&self, renames: &[(String, String)]) -> impl Iterator<Item = Ask> {
        let allocators = match self.allocators {
            Allocators::Default => Vec::new(),
            Allocators::Explicit(ask) => vec![ask],
            Allocators::Same(ask) => vec![ask],
        };
        [self.vector.question(), self.boxed.question(), self.payload]
            .into_iter()
            .chain(allocators)
            .filter(move |_| self.vector.may_match(renames) && self.boxed.may_match(renames))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (self.vector.resolves(facts)
            && self.boxed.resolves(facts)
            && facts.holds(self.payload.span, self.payload.want)
            && self.allocators_match(facts))
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "`Vec<T>` is already on the heap, the boxing is unnecessary",
        })
    }

    fn allocators_match(&self, facts: &Facts) -> bool {
        match self.allocators {
            Allocators::Default => true,
            Allocators::Same(ask) => facts.holds(ask.span, ask.want),
            Allocators::Explicit(ask) => facts
                .listed_for(ask)
                .is_some_and(|path| path == "alloc::alloc::Global"),
        }
    }

    #[must_use]
    pub fn edit(&self) -> crate::SourceEdit {
        crate::SourceEdit {
            range: self.range,
            replacement: format!("Vec<{}>", self.payload_text),
        }
    }
}

#[cfg(test)]
#[path = "tests/vec_box.rs"]
mod tests;
