use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::ptr_eq",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub const MESSAGE: &str = "use `ptr::eq` when comparing raw pointers";

use ra_ap_syntax::{SyntaxNode, ast};
use whippy_evidence::PointerCheck;
use crate::pointer_site::{Site, comparison};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    comparison(node)?
        .iter()
        .any(|operand| matches!(operand, ast::Expr::CastExpr(_)))
        .then(|| Site::new(node, node, PointerCheck::PointerEquality, &LINT, MESSAGE))
}

#[path = "tests/ptr_eq.rs"]
#[cfg(test)]
mod tests;
