use whippy_levels::{Level, Lint};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::PointerCheck;
use crate::pointer_site::{Site, call_name};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::transmute_ptr_to_ref",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};
pub const MESSAGE: &str = "transmute from a pointer type to a reference type";
#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::CallExpr::cast(node.clone())?;
    (call_name(&call)?.text() == "transmute").then(|| {
        Site::new(
            node,
            node,
            PointerCheck::PointerReferenceTransmute,
            &LINT,
            MESSAGE,
        )
    })
}
#[path = "tests/transmute_ptr_to_ref.rs"]
#[cfg(test)]
mod tests;
