"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::maybe_infinite_iter"
SOURCE = """#![warn(clippy::maybe_infinite_iter)]
use std::iter::repeat;
fn main() {
    let _ = (3..).any(|n| n == 19);
    let _ = (2..).all(|n| n < 19);
    let _ = (1..).find(|n| *n == 9);
    let _ = (5..).position(|n| n == 8);
    let _ = (0..).zip((2..).take_while(|n| *n < 8)).count();
    let _ = repeat(7).take_while(|n| *n != 0).chain(0..3).max();
    let _ = (4..).scan(0, |a, b| { *a += b; Some(*a) }).min();
    let _ = (4..7).any(|n| n == 3);
    let _ = (1..).take(8).all(|n| n < 5);
    let _ = (0..).zip(0..7).take_while(|_| true).count();
    let _ = repeat(7).take_while(|_| true).next();
    let _ = Custom.any(|_| true);
}
mod finite {
    fn repeat(n: u32) -> std::ops::Range<u32> { 0..n }
    fn demo() { let _ = repeat(9).any(|n| n == 8); }
}
struct Custom;
impl Custom { fn any(self, _: impl Fn(i32) -> bool) -> bool { false } }
#[allow(clippy::maybe_infinite_iter)]
fn suppressed() { let _ = (7..).find(|n| *n == 9); }
"""



def main():
    changed = SOURCE.replace("(3..)", "(3..12)")
    reversal(LINT, SOURCE, tuple(range(4, 11)), changed, tuple(range(5, 11)))
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
