use crate::iterator_map_site::{Method, Site};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::IteratorMap;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::search_is_some",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::named(call, "is_some")?;
    let ast::Expr::MethodCallExpr(find) = crate::iterator_map_site::bare(call.receiver()?)? else {
        return None;
    };
    (find.name_ref()?.text() == "find").then_some(())?;
    let start = find.name_ref()?.syntax().text_range().start();
    let end = call.syntax().text_range().end();
    Some(Site::new(
        method.expression(),
        ra_ap_syntax::TextRange::new(start, end),
        IteratorMap::SearchIsSome,
        &LINT,
        "called `is_some()` after searching an `Iterator` with `find`",
    ))
}

#[cfg(test)]
#[path = "tests/search_is_some.rs"]
mod tests;
