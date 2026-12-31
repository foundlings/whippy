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
/// Each enclosing tail block has its own diagnostic span but shares the cast query.
pub fn collect(node: &SyntaxNode, sites: &mut Vec<Site>) {
    if ast::CastExpr::cast(node.clone())
        .and_then(|cast| cast.expr())
        .is_none()
    {
        return;
    }
    let site = |report: &SyntaxNode| {
        Site::new(
            node,
            report,
            PointerCheck::SliceElementSizeTransmute,
            &LINT,
            MESSAGE,
        )
    };
    let start = sites.len();
    let mut parents = node.ancestors().skip(1);
    while let Some(parent) = parents.next() {
        if ast::CastExpr::can_cast(parent.kind()) {
            sites.truncate(start);
            return;
        }
        if ast::ParenExpr::can_cast(parent.kind()) {
            continue;
        }
        if !ast::StmtList::can_cast(parent.kind()) {
            break;
        }
        let Some(block) = parents.next().and_then(ast::BlockExpr::cast) else {
            break;
        };
        sites.push(site(block.syntax()));
    }
    if sites.len() == start {
        sites.push(site(node));
    }
}
#[path = "tests/cast_slice_different_sizes.rs"]
#[cfg(test)]
mod tests;
