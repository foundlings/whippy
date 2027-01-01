use crate::written_types::{Path, Standard};
use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};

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
    self_associated_type: bool,
    active_initializer: Option<Ask>,
    indirect: Option<Ask>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EmptyInitializer {
    None,
    Uninitialized,
    Missing,
    Other,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let item = ast::Const::cast(node.clone())?;
        let ty = item.ty()?;
        let projected = ty
            .syntax()
            .descendants()
            .filter_map(ast::Path::cast)
            .any(|path| {
                path.qualifier()
                    .and_then(|q| q.as_single_name_ref())
                    .is_some_and(|name| name.text() == "Self")
            });
        let self_ty = matches!(&ty, ast::Type::PathType(path)
            if path.path().and_then(|p| p.as_single_name_ref()).is_some_and(|name| name.text() == "Self"));
        if projected
            && !item
                .syntax()
                .children()
                .any(|child| ast::Expr::can_cast(child.kind()))
            && matches!(&ty, ast::Type::PathType(path)
            if path.path().and_then(|path| path.qualifier()).is_some())
        {
            return None;
        }
        let outer_pointer = matches!(ty, ast::Type::PtrType(_));
        let mut paths = ty
            .syntax()
            .descendants()
            .filter_map(ast::Type::cast)
            .filter(|nested| {
                !nested.syntax().ancestors().any(|ancestor| {
                    ast::PtrType::can_cast(ancestor.kind())
                        && ty
                            .syntax()
                            .text_range()
                            .contains_range(ancestor.text_range())
                })
            })
            .filter_map(|nested| Path::lower(&nested, Standard::InteriorMutable))
            .collect::<Vec<_>>();
        let initializer = item.syntax().children().filter_map(ast::Expr::cast).last();
        if !outer_pointer {
            paths.extend(
                initializer
                    .as_ref()
                    .into_iter()
                    .flat_map(|value| value.syntax().descendants().filter_map(ast::PathExpr::cast))
                    .filter(|expression| {
                        !expression.syntax().ancestors().any(|ancestor| {
                            ast::IfExpr::can_cast(ancestor.kind())
                                || ast::MatchExpr::can_cast(ancestor.kind())
                        })
                    })
                    .filter_map(|expression| expression.path()?.qualifier())
                    .filter_map(|path| Path::lower_path(&path, Standard::InteriorMutable)),
            );
        }
        if paths.is_empty() {
            return None;
        }
        let name = item.name()?;
        if name.text() == "_" {
            return None;
        }
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only directly written empty initializers qualify"
        )]
        let empty_initializer = initializer
            .as_ref()
            .map_or(EmptyInitializer::Missing, |value| match value {
                ast::Expr::PathExpr(path)
                    if path.path().is_some_and(|path| {
                        path.qualifier().is_none()
                            && path
                                .segment()
                                .and_then(|segment| segment.name_ref())
                                .is_some_and(|name| name.text() == "None")
                    }) =>
                {
                    EmptyInitializer::None
                },
                ast::Expr::CallExpr(call)
                    if call
                        .expr()
                        .and_then(|callee| ast::PathExpr::cast(callee.syntax().clone())?.path())
                        .and_then(|path| path.segment())
                        .and_then(|segment| segment.name_ref())
                        .is_some_and(|name| name.text() == "uninit") =>
                {
                    EmptyInitializer::Uninitialized
                },
                _ => EmptyInitializer::Other,
            });
        let implementation = item.syntax().ancestors().find_map(ast::Impl::cast);
        let in_trait_impl = implementation
            .as_ref()
            .is_some_and(|imp| imp.trait_().is_some());
        let self_associated_type = projected;
        if in_trait_impl {
            // A Cell required by the trait is diagnosed on its declaration.
            if let ast::Type::PathType(path) = &ty
                && path.path()?.segment()?.name_ref()?.text() == "Cell"
            {
                return None;
            }
            if self_ty
                && let Some(ast::Type::PathType(owner)) = implementation?.self_ty()
                && owner.path()?.segment()?.name_ref()?.text() == "Cell"
            {
                return None;
            }
        }
        let active_initializer = initializer
            .as_ref()
            .filter(|value| {
                (in_trait_impl && (projected || self_ty))
                    || (!matches!(value, ast::Expr::RecordExpr(_))
                        && contains_cell_constructor(value))
            })
            .map(|value| crate::ask(value.syntax().text_range(), Want::ActiveCellInitializer));
        let indirect = initializer
            .as_ref()
            .filter(|value| {
                !outer_pointer
                    && active_initializer.is_none()
                    && (matches!(value, ast::Expr::RecordExpr(_))
                        || (self_ty || matches!(value, ast::Expr::PathExpr(_)))
                            && contains_qualified_path(value))
            })
            .map(|value| crate::ask(value.syntax().text_range(), Want::ActiveCellInitializer));
        let empty_container = match empty_initializer {
            EmptyInitializer::Uninitialized => Path::lower(&ty, Standard::MaybeUninit),
            EmptyInitializer::None | EmptyInitializer::Missing => {
                Path::lower(&ty, Standard::Option)
            },
            EmptyInitializer::Other => None,
        };
        Some(Self {
            range: name.syntax().text_range(),
            name: name.text().to_string(),
            paths,
            empty_container,
            empty_initializer,
            self_associated_type,
            active_initializer,
            indirect,
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        self.paths
            .iter()
            .map(Path::question)
            .chain(self.empty_container.iter().map(Path::question))
            .chain(self.active_initializer)
            .chain(self.indirect)
    }

    #[must_use]
    pub fn path_resolves(&self, facts: &Facts) -> bool {
        self.paths.iter().any(|path| path.resolves(facts))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if let Some(ask) = self.active_initializer
            && !matches!(facts.answer(ask.span, ask.want), Some(Answer::Holds(true)))
        {
            return None;
        }
        let known_empty = match self.empty_initializer {
            EmptyInitializer::None => {
                self.self_associated_type
                    || self
                        .empty_container
                        .as_ref()
                        .is_some_and(|container| container.resolves(facts))
            },
            EmptyInitializer::Uninitialized | EmptyInitializer::Missing => self
                .empty_container
                .as_ref()
                .is_some_and(|container| container.resolves(facts)),
            EmptyInitializer::Other => false,
        };
        if known_empty {
            return None;
        }
        (self.path_resolves(facts)
            || self
                .indirect
                .is_some_and(|ask| facts.holds(ask.span, ask.want)))
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "named constant with interior mutability",
        })
    }
}

fn contains_cell_constructor(expression: &ast::Expr) -> bool {
    expression
        .syntax()
        .descendants()
        .filter_map(ast::PathExpr::cast)
        .any(|path| {
            let Some(path) = path.path() else {
                return false;
            };
            let Some(segment) = path.segment() else {
                return false;
            };
            segment.name_ref().is_some_and(|name| name.text() == "new")
                && path.qualifier().is_some_and(|qualifier| {
                    qualifier
                        .segment()
                        .and_then(|segment| segment.name_ref())
                        .is_some_and(|name| name.text() == "Cell")
                })
        })
}

fn contains_qualified_path(expression: &ast::Expr) -> bool {
    expression
        .syntax()
        .descendants()
        .filter_map(ast::PathExpr::cast)
        .any(|path| path.path().is_some_and(|path| path.qualifier().is_some()))
}

#[cfg(test)]
#[path = "tests/declare_interior_mutable_const.rs"]
mod tests;
