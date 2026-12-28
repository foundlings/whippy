use ra_ap_syntax::ast::HasArgList as _;
use crate::iterator_map_site::{Method, Site};
use ra_ap_syntax::ast;
use whippy_evidence::IteratorMap;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::manual_try_fold",
    groups: &["clippy::all", "clippy::default", "clippy::perf"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::named(call, "fold")?;
    let mut args = call.arg_list()?.args();
    args.next()?;
    args.next()?;
    args.next().is_none().then(|| {
        Site::new(
            method.expression(),
            method.range(),
            IteratorMap::ManualTryFold,
            &LINT,
            "usage of `Iterator::fold` on a type that implements `Try`",
        )
    })
}

#[cfg(test)]
#[path = "tests/manual_try_fold.rs"]
mod tests;
