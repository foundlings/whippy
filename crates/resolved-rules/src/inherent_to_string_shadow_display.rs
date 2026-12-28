use crate::trait_impl::{Location, Site};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::ImplementationCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::inherent_to_string_shadow_display",
    groups: &["clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

#[must_use]
pub fn lower(implementation: &ast::Impl, method: &ast::Fn) -> Option<Site> {
    crate::inherent_to_string_common::eligible(implementation, method).then(|| {
        Site::new(
            implementation,
            ImplementationCheck::InherentToStringShadowDisplay,
            Location::Direct(crate::code_range(method.syntax())),
            &LINT,
            "this type implements an inherent `to_string` method that shadows `Display`",
        )
    })
}

#[cfg(test)]
#[path = "tests/inherent_to_string_shadow_display.rs"]
mod tests;
