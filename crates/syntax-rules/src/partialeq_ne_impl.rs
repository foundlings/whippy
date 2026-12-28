//! Explicit inequality overrides on the standard equality trait.
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::partialeq_ne_impl",
    groups: &["clippy::complexity", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    if !ast::Fn::can_cast(node.kind()) {
        return None;
    }
    let method = ast::Fn::cast(node.clone())?;
    if method.name()?.text() != "ne" {
        return None;
    }
    let implementation = node
        .parent()
        .and_then(|list| list.parent())
        .and_then(ast::Impl::cast)?;
    let ast::Type::PathType(trait_type) = implementation.trait_()? else {
        return None;
    };
    let path = trait_type.path()?;
    let standard = standard_path(&path) && unshadowed_library(node, &path)
        || path
            .as_single_name_ref()
            .is_some_and(|name| name.text() == "PartialEq")
            && implicit_prelude(node);
    if !standard {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: crate::item_span(node)?,
        message: "re-implementing `PartialEq::ne` is unnecessary",
    })
}

fn standard_path(path: &ast::Path) -> bool {
    let Some(segment) = path.segment() else {
        return false;
    };
    segment
        .name_ref()
        .is_some_and(|name| name.text() == "PartialEq")
        && path.qualifier().is_some_and(|module| {
            ["core", "std"].into_iter().any(|library| {
                crate::spelling(module.syntax(), &[library, "::", "cmp"])
                    || crate::spelling(module.syntax(), &["::", library, "::", "cmp"])
            })
        })
}

fn implicit_prelude(node: &SyntaxNode) -> bool {
    node.ancestors().last().is_some_and(|root| {
        !root.descendants().any(|node| {
            if let Some(trait_item) = ast::Trait::cast(node.clone()) {
                trait_item
                    .name()
                    .is_some_and(|name| name.text() == "PartialEq")
            } else if let Some(tree) = ast::UseTree::cast(node.clone()) {
                tree.star_token().is_some()
                    || introduces(&tree, "PartialEq")
                        && !tree.path().is_some_and(|path| {
                            standard_path(&path) && unshadowed_library(&node, &path)
                        })
            } else {
                ast::Attr::cast(node).is_some_and(|attr| {
                    attr.simple_name().as_deref() == Some("no_implicit_prelude")
                })
            }
        })
    })
}

fn unshadowed_library(node: &SyntaxNode, path: &ast::Path) -> bool {
    let Some(library) = path.qualifier().and_then(|module| module.qualifier()) else {
        return false;
    };
    let Some(segment) = library.segment() else {
        return false;
    };
    if segment.coloncolon_token().is_some() {
        return true;
    }
    let Some(name) = segment.name_ref() else {
        return false;
    };
    let name = name.text();
    node.ancestors().last().is_some_and(|root| {
        !root.descendants().any(|node| {
            ast::Module::cast(node.clone())
                .and_then(|module| module.name())
                .is_some_and(|module| module.text() == name)
                || ast::UseTree::cast(node)
                    .is_some_and(|tree| tree.star_token().is_some() || introduces(&tree, name))
        })
    })
}

fn introduces(tree: &ast::UseTree, name: &str) -> bool {
    match tree.rename() {
        Some(rename) => rename.name().is_some_and(|alias| alias.text() == name),
        None => tree
            .path()
            .and_then(|path| path.segment())
            .and_then(|segment| segment.name_ref())
            .is_some_and(|segment| segment.text() == name),
    }
}

#[cfg(test)]
#[path = "tests/partialeq_ne_impl.rs"]
mod tests;
