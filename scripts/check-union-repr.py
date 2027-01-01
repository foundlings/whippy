"""Compare union layout warnings across explicit representations."""
from ordered_controls import reversal

LINT = "clippy::default_union_representation"
SOURCE = """#![warn(clippy::default_union_representation)]
union Bits { a: u8, b: i8 }
#[repr(packed)]
union Packed { a: u32, b: [u8; 4] }
#[repr(align(8))]
union Aligned { a: (), b: u8, c: u64 }
#[repr(C, packed)]
union Stable { a: u32, b: f32 }
union Only { a: u64, b: (), c: [u8; 0] }
#[allow(clippy::default_union_representation)]
union Quiet { a: i32, b: u32 }
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("repr(packed)", "repr(C, packed)")
    reversal(LINT, SOURCE, (2, 4, 6), changed, (2, 6))
