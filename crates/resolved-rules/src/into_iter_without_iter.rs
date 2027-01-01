use crate::trait_impl::{Location, Site};
use ra_ap_syntax::{AstNode, ast, ast::HasSelfType};
use whippy_evidence::ImplementationCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::into_iter_without_iter",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn lower(implementation: &ast::Impl) -> Site {
    let method = match implementation.self_ty() {
        Some(ast::Type::RefType(reference)) if reference.mut_token().is_some() => "iter_mut",
        _ => "iter",
    };
    Site::new(
        implementation,
        ImplementationCheck::IntoIterWithoutIter,
        Location::Direct(implementation.syntax().text_range()),
        &LINT,
        if method == "iter_mut" {
            "`IntoIterator` implemented for a reference type without an `iter_mut` method"
        } else {
            "`IntoIterator` implemented for a reference type without an `iter` method"
        },
    )
}

#[must_use]
pub fn has_into_iter_method(implementation: &ast::Impl) -> bool {
    implementation.assoc_item_list().is_some_and(|items| {
        items.assoc_items().any(|item| {
            matches!(item, ast::AssocItem::Fn(function)
                if function.name().is_some_and(|name| name.text() == "into_iter"))
        })
    })
}

#[cfg(test)]
#[path = "tests/into_iter_without_iter.rs"]
mod tests;
