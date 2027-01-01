"""Compare adjacent scalar bindings, including effects and macro operands."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::useless_let_if_seq"
SOURCE = """#![warn(clippy::useless_let_if_seq)]
fn touch() {}
macro_rules! positive { ($n:expr) => { $n > 0 }; }
macro_rules! increment { ($n:expr) => { $n + 1 }; }
fn inspect(condition: bool, n: i32) {
    let mut first = 0;
    if condition { first = 1; }
    let second;
    if condition { second = 2; } else { second = 0; }
    let mut third = 0;
    if condition { touch(); third = 3; } else { touch(); }
    let fourth;
    if condition { fourth = 4; } else { touch(); fourth = 0; }
    let mut fifth = 0;
    if condition { touch(); } else { fifth = 5; }
    let mut sixth = 7;
    if condition { sixth = 6; }
    sixth = 0;
    let mut reused = 0;
    if condition { reused = 1; reused = 2; }
    let mut shadow = 0;
    if condition { let mut shadow = 1; shadow = 2; }
    let mut cell = std::cell::Cell::new(1);
    if condition { cell = std::cell::Cell::new(2); }
    #[allow(clippy::useless_let_if_seq)]
    let mut exempt = 1;
    if condition { exempt = 2; }
    let last;
    if positive!(n) { last = increment!(n); } else { last = n; }
}
fn main() {}
"""


def main():
    changed = SOURCE.replace("first = 1;", "first += 1;")
    reversal(LINT, SOURCE, (6, 8, 10, 12, 16, 28), changed,
             (8, 10, 12, 16, 28), applicability="HasPlaceholders")
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
