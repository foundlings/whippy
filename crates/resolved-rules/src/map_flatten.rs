use crate::iterator_map_site::{Method, Site};
use ra_ap_syntax::{ast};
use whippy_evidence::IteratorMap;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::map_flatten",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let outer = Method::named(call, "flatten")?;
    let map = outer.mapped_receiver()?;
    let range = Method::named(&map, "map")?.range();
    Some(Site::new(
        outer.expression(),
        range.cover(outer.range()),
        IteratorMap::MapFlatten,
        &LINT,
        "called map followed by flatten",
    ))
}

#[cfg(test)]
#[path = "tests/map_flatten.rs"]
mod tests;
