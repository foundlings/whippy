"""Check the visibility of the first differing field."""
from ordered_controls import reversal

LINT = "clippy::partial_pub_fields"
SOURCE = """#![warn(clippy::partial_pub_fields)]
struct Named { a: u8, pub b: u8, pub c: u16 }
struct Private { pub a: u8, b: u8, c: u8 }
struct Tuple(pub u8, pub(crate) u8);
struct Reverse(pub(crate) u8, pub u8);
struct All(pub u8, pub u8);
struct None(u8, pub(crate) u8);
struct Empty;
#[allow(clippy::partial_pub_fields)]
struct Quiet(pub u8, u8);
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("Named { a:", "Named { pub a:")
    reversal(LINT, SOURCE, (2, 3, 4, 5), changed, (3, 4, 5))
