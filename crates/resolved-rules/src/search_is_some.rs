use crate::iterator_map_site::{Method, Site};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::IteratorMap;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::search_is_some",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::one_of(call, &["is_some", "is_none"])?;
    let ast::Expr::MethodCallExpr(find) = crate::iterator_map_site::bare(call.receiver()?)? else {
        return None;
    };
    (find.name_ref()?.text() == "find").then_some(())?;
    let range = if call.name_ref()?.text() == "is_some" {
        let start = find.name_ref()?.syntax().text_range().start();
        ra_ap_syntax::TextRange::new(start, call.syntax().text_range().end())
    } else {
        call.syntax().text_range()
    };
    Some(Site::new(
        method.expression(),
        range,
        IteratorMap::SearchIsSome,
        &LINT,
        "called `is_some()` after searching an `Iterator` with `find`",
    ))
}

#[cfg(test)]
#[path = "tests/search_is_some.rs"]
mod tests;
