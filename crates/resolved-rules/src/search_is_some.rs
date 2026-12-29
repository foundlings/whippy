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
    let search_name = find.name_ref()?;
    let is_some = call.name_ref()?.text() == "is_some";
    let message = match (search_name.text().as_ref(), is_some) {
        ("find", true) => "called `is_some()` after searching an `Iterator` with `find`",
        ("find", false) => "called `is_none()` after searching an `Iterator` with `find`",
        ("position", true) => "called `is_some()` after searching an `Iterator` with `position`",
        ("position", false) => "called `is_none()` after searching an `Iterator` with `position`",
        ("rposition", true) => "called `is_some()` after searching an `Iterator` with `rposition`",
        ("rposition", false) => "called `is_none()` after searching an `Iterator` with `rposition`",
        _ => return None,
    };
    let range = if is_some {
        let start = search_name.syntax().text_range().start();
        ra_ap_syntax::TextRange::new(start, call.syntax().text_range().end())
    } else {
        call.syntax().text_range()
    };
    Some(Site::new(
        method.expression(),
        range,
        IteratorMap::SearchIsSome,
        &LINT,
        message,
    ))
}

#[cfg(test)]
#[path = "tests/search_is_some.rs"]
mod tests;
