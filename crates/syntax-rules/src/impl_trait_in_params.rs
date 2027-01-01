//! Public function parameters written with `impl Trait`.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasVisibility};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::impl_trait_in_params",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub fn check(node: &SyntaxNode) -> Vec<(Candidate, TextRange, String)> {
    let Some(function) = ast::Fn::cast(node.clone()) else {
        return Vec::new();
    };
    if !is_public_target(&function) {
        return Vec::new();
    }
    let Some(parameters) = function.param_list() else {
        return Vec::new();
    };
    let Some(name) = function.name() else {
        return Vec::new();
    };
    let generic_parameters = function.generic_param_list();
    let (insertion, prefix) = if let Some(generics) = generic_parameters {
        let Some(last) = generics.generic_params().last() else {
            return Vec::new();
        };
        (TextRange::empty(last.syntax().text_range().end()), ", ")
    } else {
        (TextRange::empty(name.syntax().text_range().end()), "<")
    };

    parameters
        .params()
        .filter_map(|parameter| {
            let ty = parameter.ty()?;
            let ast::Type::ImplTraitType(impl_trait) = ty else {
                return None;
            };
            let bounds = impl_trait.type_bound_list()?.syntax().text().to_string();
            let bounds = bounds.strip_prefix(": ").unwrap_or(&bounds);
            let replacement = if prefix == "<" {
                format!("<{{ /* Generic name */ }}: {bounds}>")
            } else {
                format!(", {{ /* Generic name */ }}: {bounds}")
            };
            Some((
                Candidate {
                    lint: &LINT,
                    range: impl_trait.syntax().text_range(),
                    message: "`impl Trait` used as a function parameter",
                },
                insertion,
                replacement,
            ))
        })
        .collect()
}

fn is_public_target(function: &ast::Fn) -> bool {
    if !function
        .visibility()
        .is_some_and(|visibility| matches!(visibility.kind(), ast::VisibilityKind::Pub))
    {
        return false;
    }
    let Some(items) = function.syntax().parent().and_then(ast::AssocItemList::cast) else {
        return true;
    };
    items
        .syntax()
        .parent()
        .and_then(ast::Impl::cast)
        .is_some_and(|implementation| implementation.trait_().is_none())
}

#[cfg(test)]
#[path = "tests/impl_trait_in_params.rs"]
mod tests;
