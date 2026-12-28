use whippy_levels::{Level, Lint};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::PointerCheck;
use crate::pointer_site::{Site, call_name};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::transmutes_expressible_as_ptr_casts",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};
pub const MESSAGE: &str = "transmute can be expressed as a pointer cast";
#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::CallExpr::cast(node.clone())?;
    (call_name(&call)?.text() == "transmute"
        && crate::evaluation::Evaluation::of(node) == crate::evaluation::Evaluation::Runtime)
        .then(|| {
            Site::new(
                node,
                node,
                PointerCheck::PointerCastTransmute,
                &LINT,
                MESSAGE,
            )
        })
}
#[path = "tests/transmutes_expressible_as_ptr_casts.rs"]
#[cfg(test)]
mod tests;
