use crate::iterator_map_site::{Method, Site, closure};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::IteratorMap;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::filter_map_bool_then",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::named(call, "filter_map")?;
    let body = closure(method.argument()?)?.body()?;
    Method::named(
        &ast::MethodCallExpr::cast(crate::iterator_map_site::tail(body)?.syntax().clone())?,
        "then",
    )?;
    Some(Site::new(
        call.syntax().text_range(),
        method.range(),
        IteratorMap::FilterMapBoolThen,
        &LINT,
        "usage of bool::then in filter_map",
    ))
}

#[cfg(test)]
#[path = "tests/filter_map_bool_then.rs"]
mod tests;
