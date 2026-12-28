use crate::iterator_map_site::{Method, Site};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::IteratorMap;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iter_overeager_cloned",
    groups: &["clippy::all", "clippy::default", "clippy::perf"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::one_of(call, &["take", "skip"])?;
    let ast::Expr::MethodCallExpr(cloned) = crate::iterator_map_site::bare(call.receiver()?)?
    else {
        return None;
    };
    (cloned.name_ref()?.text() == "cloned").then_some(())?;
    Some(Site::new(
        method.expression(),
        call.syntax().text_range(),
        IteratorMap::EagerClone,
        &LINT,
        "unnecessarily eager cloning of iterator items",
    ))
}

#[cfg(test)]
#[path = "tests/iter_overeager_cloned.rs"]
mod tests;
