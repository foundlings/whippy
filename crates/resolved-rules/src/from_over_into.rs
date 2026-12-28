use crate::trait_impl::{Location, Site};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::ImplementationCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::from_over_into",
    groups: &["clippy::style", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(implementation: &ast::Impl) -> Option<Site> {
    if implementation.assoc_item_list()?.assoc_items().count() != 1 {
        return None;
    }
    Some(Site::new(
        implementation,
        ImplementationCheck::DirectInto,
        Location::Direct(crate::code_range(implementation.syntax())),
        &LINT,
        "an implementation of `From` is preferred since it gives you `Into<_>` for free where the reverse isn't true",
    ))
}

#[cfg(test)]
#[path = "tests/from_over_into.rs"]
mod tests;
