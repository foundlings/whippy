use crate::iterator_map_site::{Site, predicate_map};
use ra_ap_syntax::ast;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_find_map",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    predicate_map(
        call,
        "find",
        &LINT,
        "`find(..).map(..)` can be simplified as `find_map(..)`",
    )
}

#[cfg(test)]
#[path = "tests/manual_find_map.rs"]
mod tests;
