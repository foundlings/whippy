use crate::iterator_map_site::{Method, Site, bare, closure, tail};
use ra_ap_syntax::{TextRange, ast};
use whippy_evidence::IteratorMap;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::result_filter_map",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let map = Method::named(call, "map")?;
    let ast::Expr::MethodCallExpr(filter) = bare(call.receiver()?)? else {
        return None;
    };
    let filter = Method::named(&filter, "filter")?;
    if !callback_named(filter.argument()?, "is_ok") || !callback_named(map.argument()?, "unwrap") {
        return None;
    }
    Some(Site::new(
        map.expression(),
        TextRange::new(filter.range().start(), map.range().end()),
        IteratorMap::ResultFilterMap,
        &LINT,
        "filtering `Result` for `Ok` then force-unwrapping can be one type-safe operation",
    ))
}

fn callback_named(expression: ast::Expr, wanted: &str) -> bool {
    if let ast::Expr::PathExpr(path) = &expression {
        return path
            .path()
            .and_then(|path| path.segment())
            .and_then(|segment| segment.name_ref())
            .is_some_and(|name| name.text() == wanted);
    }
    closure(expression)
        .and_then(|closure| closure.body())
        .and_then(tail)
        .is_some_and(|body| {
            matches!(body, ast::Expr::MethodCallExpr(call)
            if call.name_ref().is_some_and(|name| name.text() == wanted))
        })
}

#[cfg(test)]
#[path = "tests/result_filter_map.rs"]
mod tests;
