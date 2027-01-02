"""Compare must_use_unit with the pinned driver."""
from ordered_controls import reversal

LINT = "clippy::must_use_unit"
SOURCE = """#![deny(clippy::must_use_unit)]
#[cfg_attr(all(), must_use, deprecated)]
fn first() {}
#[cfg_attr(all(), deprecated, doc = "note", must_use)]
fn last() -> () {}
#[cfg_attr(any(), must_use)]
fn inactive() {}
#[cfg_attr(all(), doc = "must_use")]
fn text() {}
#[cfg_attr(all(), must_use)]
fn value() -> u8 { 4 }
fn main() {}
"""


if __name__ == "__main__":
    reversal(LINT, SOURCE, (3, 5), SOURCE.replace("deny(", "allow("))
