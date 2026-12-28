use crate::iterator_map_site::{Method, Site};
use ra_ap_syntax::{AstNode, ast, ast::RangeItem};
use whippy_evidence::IteratorMap;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::infinite_iter",
    groups: &["clippy::all", "clippy::default", "clippy::correctness"],
    default: Level::Deny,
};

pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::named(call, "count")?;
    infinite_source(crate::iterator_map_site::bare(call.receiver()?)?).then_some(())?;
    Some(Site::new(
        method.expression(),
        call.syntax().text_range(),
        IteratorMap::InfiniteConsumer,
        &LINT,
        "infinite iteration detected",
    ))
}

fn infinite_source(expression: ast::Expr) -> bool {
    match expression {
        ast::Expr::CallExpr(repeat) => repeat
            .expr()
            .is_some_and(|path| path.syntax().text().to_string().contains("repeat")),
        ast::Expr::RangeExpr(range) => range.end().is_none(),
        ast::Expr::MethodCallExpr(call)
            if call.name_ref().is_some_and(|name| {
                matches!(
                    name.text(),
                    "map"
                        | "filter"
                        | "skip"
                        | "inspect"
                        | "enumerate"
                        | "cloned"
                        | "rev"
                        | "peekable"
                        | "fuse"
                )
            }) =>
        {
            call.receiver()
                .and_then(crate::iterator_map_site::bare)
                .is_some_and(infinite_source)
        },
        ast::Expr::ParenExpr(paren) => paren.expr().is_some_and(infinite_source),
        _ => false,
    }
}

#[cfg(test)]
#[path = "tests/infinite_iter.rs"]
mod tests;
