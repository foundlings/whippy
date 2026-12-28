use crate::iterator_map_site::{Method, Site};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::IteratorMap;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iter_out_of_bounds",
    groups: &["clippy::all", "clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::named(call, "skip")?;
    let ast::Expr::MethodCallExpr(iter) = crate::iterator_map_site::bare(call.receiver()?)? else {
        return None;
    };
    if iter.name_ref()?.text() != "iter" {
        return None;
    }
    let ast::Expr::ArrayExpr(array) = crate::iterator_map_site::bare(iter.receiver()?)? else {
        return None;
    };
    let argument = method.argument()?;
    let skipped = argument.syntax().text().to_string().parse::<usize>().ok()?;
    (skipped > array.exprs().count()).then_some(())?;
    Some(Site::new(
        method.expression(),
        call.syntax().text_range(),
        IteratorMap::OutOfBoundsSkip,
        &LINT,
        "this `.skip()` call skips more items than the iterator will produce",
    ))
}

#[cfg(test)]
#[path = "tests/iter_out_of_bounds.rs"]
mod tests;
