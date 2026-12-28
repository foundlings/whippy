use crate::trait_impl::{Location, Site};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::ImplementationCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::infallible_try_from",
    groups: &["clippy::suspicious", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(implementation: &ast::Impl) -> Site {
    Site::new(
        implementation,
        ImplementationCheck::InfallibleTryFrom,
        Location::Direct(crate::code_range(implementation.syntax())),
        &LINT,
        "infallible TryFrom impl; consider implementing From instead",
    )
}

#[cfg(test)]
#[path = "tests/infallible_try_from.rs"]
mod tests;
