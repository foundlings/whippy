use crate::iterator_map_site::{Method, Site};
use ra_ap_syntax::ast;
use whippy_evidence::IteratorMap;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::suspicious_map",
    groups: &["clippy::all", "clippy::default", "clippy::suspicious"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::named(call, "count")?;
    let ast::Expr::MethodCallExpr(mapped) = crate::iterator_map_site::bare(call.receiver()?)?
    else {
        return None;
    };
    let mapping = Method::named(&mapped, "map")?;
    mapping.argument()?;
    Some(Site::new(
        method.expression(),
        method.expression(),
        IteratorMap::SuspiciousMap,
        &LINT,
        "this call to `map()` won't have an effect on the call to `count()`",
    ))
}

#[cfg(test)]
#[path = "tests/suspicious_map.rs"]
mod tests;
