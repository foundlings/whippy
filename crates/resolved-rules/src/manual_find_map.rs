use crate::iterator_map_site::{Method, Site};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::IteratorMap;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_find_map",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::named(call, "map")?;
    let ast::Expr::MethodCallExpr(find) = crate::iterator_map_site::bare(call.receiver()?)? else {
        return None;
    };
    let extraction = method.argument()?.syntax().text().to_string();
    if find.name_ref()?.text() != "find"
        || !(extraction.contains("unwrap") || extraction.contains("expect"))
    {
        return None;
    }
    let start = find.name_ref()?.syntax().text_range().start();
    let end = call.syntax().text_range().end();
    Some(Site::new(
        method.expression(),
        ra_ap_syntax::TextRange::new(start, end),
        IteratorMap::ManualFindMap,
        &LINT,
        "`find(..).map(..)` can be simplified as `find_map(..)`",
    ))
}

#[cfg(test)]
#[path = "tests/manual_find_map.rs"]
mod tests;
