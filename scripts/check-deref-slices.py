"""Check complete borrows, mutable reborrows and method receiver parentheses."""
from ordered_controls import reversal

LINT = "clippy::deref_by_slicing"
SOURCE = """#![warn(clippy::deref_by_slicing)]
use std::io::Read;
fn consume(mut data: Vec<u16>, text: String, input: &[u8], view: &mut [u16]) {
    let _ = &data[..];
    let _ = &mut data[..];
    let _ = &text[..];
    let _ = &mut view[..];
    let _ = &view[..];
    let indirect = &mut data;
    let _ = &indirect[..];
    let _ = &mut indirect[..];
    let nested = &input;
    let _ = &nested[..];
    let _ = (&input[..]).read_to_end(&mut Vec::new());
    let _ = &data[1..];
    let _ = &mut data[..2];
    let _ = &input[..];
    let fixed = [1u8; 3];
    let _ = &fixed[..];
}
fn main() {}
"""

if __name__ == "__main__":
    lines = (4, 5, 6, 7, 8, 10, 11, 13, 14)
    changed = SOURCE.replace("&data[..]", "&*data", 1)
    reversal(LINT, SOURCE, lines, changed, lines[1:], applicability="MachineApplicable")
