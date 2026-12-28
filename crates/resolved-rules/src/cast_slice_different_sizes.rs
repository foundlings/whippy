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
    let mut report = node.clone();
    let mut parents = node.ancestors().skip(1);
    while let Some(parent) = parents.next() {
        if ast::CastExpr::can_cast(parent.kind()) {
            return None;
        }
        if ast::ParenExpr::can_cast(parent.kind()) {
            continue;
        }
        if !ast::StmtList::can_cast(parent.kind()) {
            break;
        }
        let block = ast::BlockExpr::cast(parents.next()?)?;
        report = block.syntax().clone();
    }
    Some(Site::new(
        node,
        &report,
        PointerCheck::SliceElementSizeTransmute,
        &LINT,
        MESSAGE,
    ))
}
#[path = "tests/cast_slice_different_sizes.rs"]
#[cfg(test)]
mod tests;
