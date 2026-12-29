use crate::iterator_map_site::{Method, Site, bare};
use ra_ap_syntax::ast;
use whippy_evidence::IteratorMap;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::inspect_for_each",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let for_each = Method::named(call, "for_each")?;
    let ast::Expr::MethodCallExpr(inspect) = bare(call.receiver()?)? else {
        return None;
    };
    let inspect = Method::named(&inspect, "inspect")?;
    inspect.argument()?;
    Some(Site::new(
        for_each.expression(),
        ra_ap_syntax::TextRange::new(inspect.range().start(), for_each.range().end()),
        IteratorMap::InspectForEach,
        &LINT,
        "called `inspect(..).for_each(..)` on an `Iterator`",
    ))
}

#[cfg(test)]
#[path = "tests/inspect_for_each.rs"]
mod tests;
