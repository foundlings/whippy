use crate::iterator_map_site::{Site, predicate_map};
use ra_ap_syntax::ast;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_filter_map",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    predicate_map(
        call,
        "filter",
        &LINT,
        "`filter(..).map(..)` can be simplified as `filter_map(..)`",
    )
}

#[cfg(test)]
#[path = "tests/manual_filter_map.rs"]
mod tests;
