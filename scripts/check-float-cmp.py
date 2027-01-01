"""Compare strict scalar and array float equality controls with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::float_cmp"

SCALAR = """#![warn(clippy::float_cmp)]
fn compare(x: f64, y: f64) {
    x == y;
    x != 1.25;
    (x + 2.0) == y;
    x == 0.0;
    x != f64::INFINITY;
    x < y;
    x.signum() == y.signum();
    const VALUE: f64 = 2.5;
    x == VALUE;
    #[allow(clippy::float_cmp)]
    let _ = x == y;
}
fn eq_helper(x: f32, y: f32) -> bool { x == y }
fn negative(i: usize, x: f64, p: *const u8, q: *const u8) {
    const ZEROS: [f64; 2] = [0.0, 0.0];
    let _ = ZEROS[i] == x;
    let _ = i == 2;
    let _ = p == q;
}
fn main() {}
"""

ARRAY = """#![warn(clippy::float_cmp)]
fn compare() {
    let left = [1.0_f32, 2.0];
    let right = [3.0_f32, 4.0];
    left == right;
    left != [5.0, 6.0];
    [0.0_f32, 0.0] == left;
}
fn main() {}
"""

DEFAULT = """fn compare(x: f64, y: f64) {
    x == y;
}
fn main() {}
"""


def main():
    scalar_changed = SCALAR.replace("x == y", "x < y", 1)
    reversal(LINT, SCALAR, (3, 4, 5), scalar_changed, (4, 5),
             applicability="HasPlaceholders")

    array_changed = ARRAY.replace("left == right", "left < right", 1)
    reversal(LINT, ARRAY, (5, 6), array_changed, (6,))

    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("pinned default silence", Counter(), driver(folder, DEFAULT, {LINT}))
        check(root, DEFAULT, {LINT}, Counter())


if __name__ == "__main__":
    main()
