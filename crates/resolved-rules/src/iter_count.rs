use crate::iterator_map_site::{Method, Site};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::IteratorMap;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iter_count",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::named(call, "count")?;
    let ast::Expr::MethodCallExpr(iter) = crate::iterator_map_site::bare(call.receiver()?)? else {
        return None;
    };
    [
        "iter",
        "iter_mut",
        "into_iter",
        "values",
        "values_mut",
        "keys",
    ]
    .iter()
    .any(|name| iter.name_ref().is_some_and(|actual| actual.text() == *name))
    .then_some(())?;
    Some(Site::new(
        method.expression(),
        call.syntax().text_range(),
        IteratorMap::CollectionCount,
        &LINT,
        "called `.iter().count()` on a collection",
    ))
}

#[cfg(test)]
#[path = "tests/iter_count.rs"]
mod tests;
