use crate::trait_impl::{Location, Site, automatically_derived};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::ImplementationCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::non_canonical_partial_ord_impl",
    groups: &["clippy::suspicious", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(implementation: &ast::Impl) -> Option<Site> {
    (!automatically_derived(implementation)).then(|| {
        Site::new(
            implementation,
            ImplementationCheck::PartialOrdOnOrd,
            Location::Direct(crate::code_range(implementation.syntax())),
            &LINT,
            "non-canonical implementation of `partial_cmp` on an `Ord` type",
        )
    })
}

#[cfg(test)]
#[path = "tests/non_canonical_partial_ord_impl.rs"]
mod tests;
