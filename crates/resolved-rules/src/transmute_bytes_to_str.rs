use whippy_levels::{Level, Lint};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::PointerCheck;
use crate::pointer_site::{Site, call_name};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::transmute_bytes_to_str",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};
pub const MESSAGE: &str = "transmute from a byte slice reference to a string reference";
#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::CallExpr::cast(node.clone())?;
    (call_name(&call)?.text() == "transmute").then(|| {
        Site::new(
            node,
            node,
            PointerCheck::BytesStringTransmute,
            &LINT,
            MESSAGE,
        )
    })
}
#[path = "tests/transmute_bytes_to_str.rs"]
#[cfg(test)]
mod tests;
