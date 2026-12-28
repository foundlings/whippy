use whippy_levels::{Level, Lint};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::PointerCheck;
use crate::pointer_site::{Site, call_name};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::transmute_null_to_fn",
    groups: &["clippy::all", "clippy::default", "clippy::correctness"],
    default: Level::Deny,
};
pub const MESSAGE: &str = "transmuting a known null pointer into a function pointer";
#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::CallExpr::cast(node.clone())?;
    (call_name(&call)?.text() == "transmute").then(|| {
        Site::new(
            node,
            node,
            PointerCheck::NullFunctionTransmute,
            &LINT,
            MESSAGE,
        )
    })
}
#[path = "tests/transmute_null_to_fn.rs"]
#[cfg(test)]
mod tests;
