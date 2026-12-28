use crate::iterator_map_site::{Method, Site, identity_input};
use ra_ap_syntax::{ast};
use whippy_evidence::IteratorMap;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::filter_map_identity",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::named(call, "filter_map")?;
    identity_input(method.argument()?)?;
    Some(Site::new(
        method.expression(),
        method.range(),
        IteratorMap::FilterMapIdentity,
        &LINT,
        "use of filter_map with an identity function",
    ))
}

#[cfg(test)]
#[path = "tests/filter_map_identity.rs"]
mod tests;
