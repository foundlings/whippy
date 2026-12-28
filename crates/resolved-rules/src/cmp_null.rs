use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::cmp_null",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub const MESSAGE: &str = "compare with null using the `.is_null()` method";

use ra_ap_syntax::{SyntaxNode, ast, ast::HasArgList};
use whippy_evidence::PointerCheck;
use crate::pointer_site::{Site, comparison};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    comparison(node)?
        .iter()
        .any(|operand| matches!(operand, ast::Expr::CallExpr(call) if call.arg_list().is_some_and(|args| args.args().next().is_none())))
        .then(|| Site::new(node, node, PointerCheck::NullComparison, &LINT, MESSAGE))
}

#[path = "tests/cmp_null.rs"]
#[cfg(test)]
mod tests;
