//! Literal arguments to raw pointer offset methods.

use ra_ap_syntax::{SyntaxNode, TextRange};
use whippy_levels::{Level, Lint};
use crate::pointer_site::Site;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::ptr_offset_by_literal",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub const MESSAGE: &str = "use of a pointer offset method with a literal";

pub struct LiteralOffsetEdit {
    pub call: TextRange,
    pub changes: Vec<crate::SourceEdit>,
    pub message: String,
}

#[must_use]
pub fn lower(_node: &SyntaxNode) -> Option<(Site, Option<LiteralOffsetEdit>)> {
    None
}

#[cfg(test)]
#[path = "tests/ptr_offset_by_literal.rs"]
mod tests;
