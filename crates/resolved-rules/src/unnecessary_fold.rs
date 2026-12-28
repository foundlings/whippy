use crate::iterator_map_site::{Method, Site};
use ra_ap_syntax::{AstNode, ast, ast::HasArgList};
use whippy_evidence::IteratorMap;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_fold",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::named(call, "fold")?;
    let mut arguments = call.arg_list()?.args();
    arguments.next()?;
    let ast::Expr::ClosureExpr(closure) = arguments.next()? else {
        return None;
    };
    arguments.next().is_none().then_some(())?;
    let body = closure.body()?;
    let text = body.syntax().text().to_string();
    ["+", "*", "&&", "||"]
        .iter()
        .any(|op| text.contains(op))
        .then_some(())?;
    Some(Site::new(
        method.expression(),
        method.range(),
        IteratorMap::UnnecessaryFold,
        &LINT,
        "this `.fold` can be written more succinctly using another method",
    ))
}

#[cfg(test)]
#[path = "tests/unnecessary_fold.rs"]
mod tests;
