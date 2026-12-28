use whippy_levels::{Level, Lint};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::PointerCheck;
use crate::pointer_site::Site;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::cast_slice_different_sizes",
    groups: &["clippy::all", "clippy::default", "clippy::correctness"],
    default: Level::Deny,
};
pub const MESSAGE: &str =
    "casting raw slices with different element sizes does not adjust the count";
#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let cast = ast::CastExpr::cast(node.clone())?;
    cast.expr()?;
    Some(Site::new(
        node,
        node,
        PointerCheck::SliceElementSizeTransmute,
        &LINT,
        MESSAGE,
    ))
}
#[path = "tests/cast_slice_different_sizes.rs"]
#[cfg(test)]
mod tests;
