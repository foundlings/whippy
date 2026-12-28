use ra_ap_syntax::SyntaxNode;
use whippy_levels::{Level, Lint};
use crate::range_offset::{Offset, RangeOffset};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::range_minus_one",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<RangeOffset> {
    RangeOffset::lower(node, Offset::MinusOne)
}

#[cfg(test)]
#[path = "tests/range_minus_one.rs"]
mod tests;
