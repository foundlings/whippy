use crate::iterator_map_site::{Method, Site, closure};
use ra_ap_syntax::{ast};
use whippy_evidence::IteratorMap;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unnecessary_filter_map",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::named(call, "filter_map")?;
    closure(method.argument()?)?;
    Some(Site::new(
        method.expression(),
        method.range(),
        IteratorMap::UnnecessaryOptionMap,
        &LINT,
        "this filter_map can be written more simply",
    ))
}

#[cfg(test)]
#[path = "tests/unnecessary_filter_map.rs"]
mod tests;
