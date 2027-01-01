"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::mixed_read_write_in_expression"
SOURCE = """#![warn(clippy::mixed_read_write_in_expression)]
struct Pair { a: i32, b: i32 }
fn main() {
    let mut n = 0;
    let _ = { n = 1; 2 } + n;
    n += { n = 2; 1 };
    let pair = Pair { a: 1, b: 2 };
    let _ = Pair { a: n, ..{ n = 3; pair } };
    let _ = || { let mut x = 0; x += { x = 1; 2 }; };
    let _ = { n = 1; true } && n > 0;
    let _ = { n = 0; true } || n == 0;
    let _ = { let mut n = 1; n = 2; 0 } + n;
    n = { n = 20; 2 };
    let _ = (n, || n = 1);
    let _ = ({ let _ = &n; 1 }, { n = 2; n });
}
#[allow(clippy::mixed_read_write_in_expression)]
fn quiet(mut n: i32) { n += { n = 0; 2 }; }
"""


def main():
    changed = SOURCE.replace('2 } + n;', '2 } + 4;', 1)
    reversal(LINT, SOURCE, (5, 6, 8, 9), changed, (6, 8, 9), applicability=None)
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
