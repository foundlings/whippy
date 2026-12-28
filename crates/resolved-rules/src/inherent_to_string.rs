use crate::trait_impl::{Location, Site};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::ImplementationCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::inherent_to_string",
    groups: &["clippy::style", "clippy::default"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(implementation: &ast::Impl, method: &ast::Fn) -> Option<Site> {
    crate::inherent_to_string_common::eligible(implementation, method).then(|| {
        Site::new(
            implementation,
            ImplementationCheck::InherentToString,
            Location::Direct(crate::code_range(method.syntax())),
            &LINT,
            "implementation of inherent method `to_string(&self) -> String`",
        )
    })
}

#[cfg(test)]
#[path = "tests/inherent_to_string.rs"]
mod tests;
