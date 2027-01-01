"""Require two floating operands in a while condition."""
from ordered_controls import reversal

LINT = "clippy::while_float"
SOURCE = """#![warn(clippy::while_float)]
fn scan(mut a: f32, b: f32, mut d: f64, mut n: usize) {
    while a < b { a += 1.0; }
    while d >= 0.1 { d -= 1.0; }
    while 1.0 != d { d += 1.0; }
    while n < 3 { n += 1; }
    if a < b { return; }
    while a < b && n < 3 { n += 1; }
    #[allow(clippy::while_float)]
    while a < b { a += 2.0; }
}
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("while a < b", "if a < b", 1)
    reversal(LINT, SOURCE, (3, 4, 5), changed, (4, 5))
