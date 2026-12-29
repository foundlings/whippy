use crate::iterator_map_site::{Method, Site};
use ra_ap_syntax::{AstNode, ast, ast::HasArgList};
use whippy_evidence::IteratorMap;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_fold",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::named(call, "fold")?;
    let mut arguments = call.arg_list()?.args();
    arguments.next()?;
    let callback = arguments.next()?;
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only a closure or function path can prove a supported operation"
    )]
    match callback {
        ast::Expr::ClosureExpr(closure) => {
            let body = closure.body()?;
            let text = body.syntax().text().to_string();
            ["+", "*", "&&", "||"]
                .iter()
                .any(|op| text.contains(op))
                .then_some(())?;
        },
        ast::Expr::PathExpr(path) => {
            let name = path.path()?.segments().last()?.name_ref()?;
            matches!(name.text(), "add" | "mul").then_some(())?;
        },
        _ => return None,
    };
    arguments.next().is_none().then_some(())?;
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
