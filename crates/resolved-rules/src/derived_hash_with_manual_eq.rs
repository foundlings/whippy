use crate::trait_impl::{Location, Site, automatically_derived};
use ra_ap_syntax::ast;
use whippy_evidence::ImplementationCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::derived_hash_with_manual_eq",
    groups: &["clippy::correctness", "clippy::default", "clippy::all"],
    default: Level::Deny,
};

#[must_use]
pub fn lower(implementation: &ast::Impl) -> Option<Site> {
    (!automatically_derived(implementation)).then(|| {
        Site::new(
            implementation,
            ImplementationCheck::DerivedHash,
            Location::Derived,
            &LINT,
            "you are deriving `Hash` but have implemented `PartialEq` explicitly",
        )
    })
}

#[cfg(test)]
#[path = "tests/derived_hash_with_manual_eq.rs"]
mod tests;
