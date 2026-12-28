use crate::iterator_map_site::{Method, Site};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::IteratorMap;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iter_kv_map",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::named(call, "map")?;
    let ast::Expr::MethodCallExpr(iter) = crate::iterator_map_site::bare(call.receiver()?)? else {
        return None;
    };
    if iter.name_ref()?.text() != "iter" {
        return None;
    }
    let ast::Expr::ClosureExpr(closure) = method.argument()? else {
        return None;
    };
    let parameter = closure.param_list()?.params().next()?.pat()?;
    let ast::Pat::TuplePat(tuple) = parameter else {
        return None;
    };
    let mut fields = tuple.syntax().children().filter_map(ast::Pat::cast);
    let first = fields.next()?;
    let second = fields.next()?;
    if fields.next().is_some() {
        return None;
    }
    let first = first.syntax().text().to_string();
    let second = second.syntax().text().to_string();
    if !((first == "_" && second != "_") || (second == "_" && first != "_")) {
        return None;
    }
    Some(Site::new(
        method.expression(),
        call.syntax().text_range(),
        IteratorMap::KeyValueMap,
        &LINT,
        "iterating on a map's values",
    ))
}

#[cfg(test)]
#[path = "tests/iter_kv_map.rs"]
mod tests;
