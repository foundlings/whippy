"""Compare scalar named-float-constant checks with pinned Clippy and edits."""
from ordered_controls import reversal

LINT = "clippy::float_cmp_const"
SOURCE = """#![warn(clippy::float_cmp_const)]
#![allow(dead_code)]
const ONE: f32 = 1.25;
const TWO: f64 = 2.5;
const THIRD: f64 = 3.75;
const ZERO: f32 = 0.0;
const INF: f64 = f64::INFINITY;
fn controls(x: f32, y: f64, n: i32) {
    let _ = x == ONE; // expect scalar f32 equality
    let _ = TWO != y; // expect scalar f64 inequality
    let _ = (x + 1.0) == ONE; // expect arithmetic operand
    let _ = (n as f64) != TWO; // expect cast operand
    let _ = y == THIRD; // expect second named f64 constant
    let _ = ONE != x; // expect reversed f32 inequality
    let _ = (y - 1.0) == THIRD; // expect f64 arithmetic operand
    let _ = ZERO == x;
    let _ = INF != y;
    let _ = x < ONE;
    let _ = x == 0.0;
    let _ = y != f64::INFINITY;
    let _ = ONE == 0.0;
    let _ = TWO != f64::NEG_INFINITY;
}
fn eq_prefixed(x: f32) -> bool { x == ONE }
mod sibling { fn local_shadow(x: f32) {
    let ONE = 1.25f32;
    let _ = x == ONE;
}
}
fn named_eq(x: f32) -> bool { x == ONE }
fn main() {}
"""


if __name__ == "__main__":
    lines = (9, 10, 11, 12, 13, 14, 15)
    changed = SOURCE.replace("x == ONE", "x < ONE", 1)
    reversal(LINT, SOURCE, lines, changed, lines[1:], applicability="HasPlaceholders")
