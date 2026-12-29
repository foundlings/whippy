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
    lower_search(call, IteratorMap::SearchIsSome)
}

#[must_use]
pub fn lower_string(call: &ast::MethodCallExpr) -> Option<Site> {
    lower_search(call, IteratorMap::StringSearch)
}

fn lower_search(call: &ast::MethodCallExpr, kind: IteratorMap) -> Option<Site> {
    let method = Method::one_of(call, &["is_some", "is_none"])?;
    let ast::Expr::MethodCallExpr(find) = crate::iterator_map_site::bare(call.receiver()?)? else {
        return None;
    };
    let search_name = find.name_ref()?;
    let is_some = call.name_ref()?.text() == "is_some";
    let message = match (kind, search_name.text(), is_some) {
        (IteratorMap::StringSearch, "find", true) => {
            "called `is_some()` after calling `find()` on a string"
        },
        (IteratorMap::StringSearch, "find", false) => {
            "called `is_none()` after calling `find()` on a string"
        },
        (IteratorMap::SearchIsSome, "find", true) => {
            "called `is_some()` after searching an `Iterator` with `find`"
        },
        (IteratorMap::SearchIsSome, "find", false) => {
            "called `is_none()` after searching an `Iterator` with `find`"
        },
        (IteratorMap::SearchIsSome, "position", true) => {
            "called `is_some()` after searching an `Iterator` with `position`"
        },
        (IteratorMap::SearchIsSome, "position", false) => {
            "called `is_none()` after searching an `Iterator` with `position`"
        },
        (IteratorMap::SearchIsSome, "rposition", true) => {
            "called `is_some()` after searching an `Iterator` with `rposition`"
        },
        (IteratorMap::SearchIsSome, "rposition", false) => {
            "called `is_none()` after searching an `Iterator` with `rposition`"
        },
        _ => return None,
    };
    let range = if is_some {
        let start = search_name.syntax().text_range().start();
        ra_ap_syntax::TextRange::new(start, call.syntax().text_range().end())
    } else {
        call.syntax().text_range()
    };
    Some(Site::new(method.expression(), range, kind, &LINT, message))
}

#[cfg(test)]
#[path = "tests/search_is_some.rs"]
mod tests;
