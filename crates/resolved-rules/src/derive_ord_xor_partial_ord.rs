use crate::trait_impl::{Location, Site, automatically_derived};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::ImplementationCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::derive_ord_xor_partial_ord",
    groups: &["clippy::correctness", "clippy::default", "clippy::all"],
    default: Level::Deny,
};

#[derive(Clone, Copy)]
pub enum WrittenOrder {
    Ord,
    PartialOrd,
}

#[must_use]
pub fn lower(implementation: &ast::Impl, manual: WrittenOrder) -> Option<Site> {
    if automatically_derived(implementation) {
        return None;
    }
    let (check, location, message) = match manual {
        WrittenOrder::Ord => (
            ImplementationCheck::ManualOrd,
            Location::DirectWithDerive(crate::code_range(implementation.syntax())),
            "you are implementing `Ord` explicitly but have derived `PartialOrd`",
        ),
        WrittenOrder::PartialOrd => (
            ImplementationCheck::DerivedOrd,
            Location::Derived,
            "you are deriving `Ord` but have implemented `PartialOrd` explicitly",
        ),
    };
    Some(Site::new(implementation, check, location, &LINT, message))
}

#[cfg(test)]
#[path = "tests/derive_ord_xor_partial_ord.rs"]
mod tests;
