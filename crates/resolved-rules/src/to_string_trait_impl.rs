use crate::trait_impl::{Location, Site};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::ImplementationCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::to_string_trait_impl",
    groups: &["clippy::style", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(implementation: &ast::Impl) -> Site {
    Site::new(
        implementation,
        ImplementationCheck::DirectToString,
        Location::Direct(crate::code_range(implementation.syntax())),
        &LINT,
        "direct implementation of `ToString`",
    )
}

#[cfg(test)]
#[path = "tests/to_string_trait_impl.rs"]
mod tests;
