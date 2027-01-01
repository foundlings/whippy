use crate::trait_impl::{Location, Site};
use ra_ap_syntax::{AstNode, ast, ast::HasName};
use whippy_evidence::ImplementationCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::copy_iterator",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn lower(implementation: &ast::Impl) -> Site {
    Site::new(
        implementation,
        ImplementationCheck::CopyIterator,
        Location::Direct(implementation.syntax().text_range()),
        &LINT,
        "you are implementing `Iterator` on a `Copy` type",
    )
}

#[must_use]
pub fn has_next_method(implementation: &ast::Impl) -> bool {
    implementation.assoc_item_list().is_some_and(|items| {
        items.assoc_items().any(|item| {
            matches!(item, ast::AssocItem::Fn(function)
                if function.name().is_some_and(|name| name.text() == "next"))
        })
    })
}

#[cfg(test)]
#[path = "tests/copy_iterator.rs"]
mod tests;
