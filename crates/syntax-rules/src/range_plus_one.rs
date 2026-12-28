use ra_ap_syntax::SyntaxNode;
use whippy_levels::{Level, Lint};
use crate::range_offset::{Offset, RangeOffset};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::range_plus_one",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<RangeOffset> {
    RangeOffset::lower(node, Offset::PlusOne)
}

#[cfg(test)]
#[path = "tests/range_plus_one.rs"]
mod tests;
