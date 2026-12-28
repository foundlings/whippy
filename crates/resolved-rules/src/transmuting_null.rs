use whippy_levels::{Level, Lint};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::PointerCheck;
use crate::pointer_site::{Site, call_name};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::transmuting_null",
    groups: &["clippy::all", "clippy::default", "clippy::correctness"],
    default: Level::Deny,
};
pub const MESSAGE: &str = "transmuting a known null pointer into a reference";
#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::CallExpr::cast(node.clone())?;
    (call_name(&call)?.text() == "transmute").then(|| {
        Site::new(
            node,
            node,
            PointerCheck::NullReferenceTransmute,
            &LINT,
            MESSAGE,
        )
    })
}
#[path = "tests/transmuting_null.rs"]
#[cfg(test)]
mod tests;
