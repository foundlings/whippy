use crate::written_types::{Path, Standard};
use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::declare_interior_mutable_const",
    groups: &["clippy::suspicious", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    pub name: String,
    paths: Vec<Path>,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let item = ast::Const::cast(node.clone())?;
        let ty = item.ty()?;
        let paths = std::iter::once(ty.clone())
            .chain(ty.syntax().descendants().filter_map(ast::Type::cast))
            .filter_map(|nested| Path::lower(&nested, Standard::InteriorMutable))
            .collect::<Vec<_>>();
        if paths.is_empty() {
            return None;
        }
        let name = item.name()?;
        if name.text() == "_" {
            return None;
        }
        Some(Self {
            range: name.syntax().text_range(),
            name: name.text().to_string(),
            paths,
        })
    }
    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        self.paths.iter().map(Path::question)
    }
    #[must_use]
    pub fn path_resolves(&self, facts: &Facts) -> bool {
        self.paths.iter().any(|path| path.resolves(facts))
    }
    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        self.path_resolves(facts).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "this constant has interior mutability",
        })
    }
}

#[cfg(test)]
#[path = "tests/declare_interior_mutable_const.rs"]
mod tests;
