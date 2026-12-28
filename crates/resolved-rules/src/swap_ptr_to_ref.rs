use whippy_levels::{Level, Lint};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::PointerCheck;
use crate::pointer_site::{Site, call_name};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::swap_ptr_to_ref",
    groups: &["clippy::all", "clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};
pub const MESSAGE: &str = "call to mem::swap with a parameter derived from a raw pointer";
#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::CallExpr::cast(node.clone())?;
    (call_name(&call)?.text() == "swap")
        .then(|| Site::new(node, node, PointerCheck::PointerDerivedSwap, &LINT, MESSAGE))
}
#[path = "tests/swap_ptr_to_ref.rs"]
#[cfg(test)]
mod tests;
