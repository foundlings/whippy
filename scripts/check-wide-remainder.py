"""Compare modulo_arithmetic with pinned Clippy."""
import os
from unittest.mock import patch

from ordered_controls import reversal

LINT = "clippy::modulo_arithmetic"
SOURCE = """#![feature(f16, f128)]
#![warn(clippy::modulo_arithmetic)]
fn half(x:f16, mut y:f16) {
    let _ = x % y;
    let _ = y % x;
    y %= x;
}
fn quad(x:f128, mut y:f128) {
    let _ = x % y;
    let _ = y % x;
    y %= x;
}
fn unsigned(x:u32, y:u32) { let _ = x % y; }
#[allow(clippy::modulo_arithmetic)]
fn quiet(x:f16, y:f16) { let _ = x % y; }
fn main() {
    let _ = 4.0f16 % 3.0f16;
    let _ = 4.0f128 % 3.0f128;
    let _ = -4.0f16 % 3.0f16;
    let _ = -4.0f128 % 3.0f128;
}
"""


if __name__ == "__main__":
    quiet = SOURCE.replace(f"#![warn({LINT})]", "")
    with patch.dict(os.environ, {"RUSTC_BOOTSTRAP": "1"}):
        reversal(LINT, SOURCE, (4, 5, 6, 9, 10, 11, 17, 18, 19, 20), quiet, applicability=None)
