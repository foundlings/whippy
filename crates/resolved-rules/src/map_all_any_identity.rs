use crate::iterator_map_site::{Method, Site, identity_input};
use ra_ap_syntax::{ast};
use whippy_evidence::IteratorMap;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::map_all_any_identity",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let outer = Method::one_of(call, &["all", "any"])?;
    identity_input(outer.argument()?)?;
    let map = outer.mapped_receiver()?;
    let range = Method::named(&map, "map")?.range();
    Some(Site::new(
        outer.expression(),
        range.cover(outer.range()),
        IteratorMap::MapAllAnyIdentity,
        &LINT,
        "usage of map followed by all or any with identity",
    ))
}

#[cfg(test)]
#[path = "tests/map_all_any_identity.rs"]
mod tests;
