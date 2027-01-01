"""Compare ordered if chains and unsupported operators."""
from ordered_controls import reversal

LINT = "clippy::comparison_chain"
SOURCE = """#![warn(clippy::comparison_chain)]
fn classify(x: i32, y: i32, z: i32) {
    if x < y {} else if x == y {} else {}
    if x > y {} else if y > x {} else {}
    if x + 2 < y * 3 {} else if x + 2 > y * 3 {} else {}
    if x < y {} else if x > z {} else {}
    if x <= y {} else if x > y {} else {}
    if x < y {} else if x > y {}
    if x > 1 {} else if x < 1 {} else if x == 1 {}
}
fn partial(x: f32, y: f32) {
    if x < y {} else if x > y {} else {}
}
const fn fixed(x: i32, y: i32) -> i32 {
    if x < y { 1 } else if x > y { 2 } else { 3 }
}
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("x == y", "x == z")
    reversal(LINT, SOURCE, (3, 4, 5, 9), changed, (4, 5, 9), applicability="HasPlaceholders")
