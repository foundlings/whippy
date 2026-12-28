use crate::iterator_map_site::{Method, Site};
use ra_ap_syntax::ast;
use whippy_evidence::IteratorMap;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::lines_filter_map_ok",
    groups: &["clippy::all", "clippy::default", "clippy::suspicious"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::one_of(call, &["filter_map", "flat_map", "flatten"])?;
    Some(Site::new(
        method.expression(),
        method.range(),
        IteratorMap::LinesFilterMapOk,
        &LINT,
        "`Result::ok` can stop after the first read error",
    ))
}

#[cfg(test)]
#[path = "tests/lines_filter_map_ok.rs"]
mod tests;
