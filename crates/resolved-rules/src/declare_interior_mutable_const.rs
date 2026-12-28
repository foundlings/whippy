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
    empty_container: Option<Path>,
    empty_initializer: EmptyInitializer,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EmptyInitializer {
    None,
    Uninitialized,
    Other,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let item = ast::Const::cast(node.clone())?;
        let ty = item.ty()?;
        let mut paths = std::iter::once(ty.clone())
            .chain(ty.syntax().descendants().filter_map(ast::Type::cast))
            .filter(|nested| {
                !nested
                    .syntax()
                    .ancestors()
                    .any(|ancestor| {
                        ast::PtrType::can_cast(ancestor.kind())
                            && ty.syntax().text_range().contains_range(ancestor.text_range())
                    })
            })
            .filter_map(|nested| Path::lower(&nested, Standard::InteriorMutable))
            .collect::<Vec<_>>();
        paths.extend(
            item.syntax()
                .descendants()
                .filter_map(ast::PathExpr::cast)
                .filter(|expression| {
                    !expression.syntax().ancestors().any(|ancestor| {
                        ast::IfExpr::can_cast(ancestor.kind())
                            || ast::MatchExpr::can_cast(ancestor.kind())
                    })
                })
                .filter_map(|expression| expression.path()?.qualifier())
                .filter_map(|path| Path::lower_path(&path, Standard::InteriorMutable)),
        );
        if paths.is_empty() {
            return None;
        }
        let name = item.name()?;
        if name.text() == "_" {
            return None;
        }
        let empty_container = Path::lower(&ty, Standard::Option)
            .or_else(|| Path::lower(&ty, Standard::MaybeUninit));
        let empty_initializer = item
            .syntax()
            .children()
            .filter_map(ast::Expr::cast)
            .last()
            .map_or(EmptyInitializer::Other, |value| match value {
                ast::Expr::PathExpr(path)
                    if path
                        .path()
                        .and_then(|path| path.segment())
                        .and_then(|segment| segment.name_ref())
                        .is_some_and(|name| name.text() == "None") =>
                {
                    EmptyInitializer::None
                },
                ast::Expr::CallExpr(call)
                    if call
                        .expr()
                        .and_then(|callee| match callee {
                            ast::Expr::PathExpr(path) => path.path(),
                            _ => None,
                        })
                        .and_then(|path| path.segment())
                        .and_then(|segment| segment.name_ref())
                        .is_some_and(|name| name.text() == "uninit") =>
                {
                    EmptyInitializer::Uninitialized
                },
                _ => EmptyInitializer::Other,
            });
        Some(Self {
            range: name.syntax().text_range(),
            name: name.text().to_string(),
            paths,
            empty_container,
            empty_initializer,
        })
    }
    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        self.paths
            .iter()
            .map(Path::question)
            .chain(self.empty_container.iter().map(Path::question))
    }
    #[must_use]
    pub fn path_resolves(&self, facts: &Facts) -> bool {
        self.paths.iter().any(|path| path.resolves(facts))
    }
    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let known_empty = self.empty_container.as_ref().is_some_and(|container| {
            container.resolves(facts)
                && self.empty_initializer != EmptyInitializer::Other
        });
        if known_empty {
            return None;
        }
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
