use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::cast_slice_from_raw_parts",
    groups: &["clippy::all", "clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

pub const MESSAGE: &str = "casting a slice reference made from raw parts to a raw slice pointer";

use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::PointerCheck;
use crate::pointer_site::{Site, slice_constructor, ungroup};

#[must_use]
pub fn explicit(node: &SyntaxNode) -> Option<Site> {
    let cast = ast::CastExpr::cast(node.clone())?;
    let mut input = ungroup(cast.expr()?)?;
    while let ast::Expr::BlockExpr(block) = input {
        input = ungroup(block.tail_expr()?)?;
    }
    matches!(input, ast::Expr::CallExpr(ref call) if slice_constructor(call))
        .then(|| Site::new(node, node, PointerCheck::RawSliceCast, &LINT, MESSAGE))
}

#[must_use]
pub fn implicit(node: &SyntaxNode) -> Option<Site> {
    slice_constructor(&ast::CallExpr::cast(node.clone())?)
        .then(|| Site::new(node, node, PointerCheck::RawSliceCast, &LINT, MESSAGE))
}

#[path = "tests/cast_slice_from_raw_parts.rs"]
#[cfg(test)]
mod tests;
