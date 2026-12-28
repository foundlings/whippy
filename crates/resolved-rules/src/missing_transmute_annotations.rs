use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::missing_transmute_annotations",
    groups: &["clippy::all", "clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

pub const MESSAGE: &str = "standard transmute omits explicit source and destination type arguments";

use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasArgList};
use whippy_evidence::PointerCheck;
use crate::pointer_site::{Site, call_name};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::CallExpr::cast(node.clone())?;
    let ast::Expr::PathExpr(path) = call.expr()? else {
        return None;
    };
    let report = path.path()?.segment()?.syntax().clone();
    let mut arguments = call.arg_list()?.args();
    (call_name(&call)?.text() == "transmute"
        && arguments.next().is_some()
        && arguments.next().is_none())
    .then(|| {
        Site::new(
            node,
            &report,
            PointerCheck::MissingTransmuteAnnotations,
            &LINT,
            MESSAGE,
        )
    })
}

#[path = "tests/missing_transmute_annotations.rs"]
#[cfg(test)]
mod tests;
