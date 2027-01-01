"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::single_option_map"
SOURCE = """#![warn(clippy::single_option_map)]
type Maybe = Option<i32>;
fn twice(n: Maybe) -> Maybe { n.map(|x| x * 2) }
fn plus(n: Option<i32>, b: i32) -> Option<i32> { n.map(|x| add(x, b + 1)) }
fn add(a: i32, b: i32) -> i32 { a + b }
fn inc(x: i32) -> i32 { x + 1 }
fn direct(n: Maybe) -> Maybe { n.map(inc) }
fn forward(n: Maybe) -> Maybe { n.map(|x| inc(x)) }
fn method(n: Maybe) -> Maybe { n.map(|x| x.abs()) }
fn multi(n: Maybe) -> Maybe { let b = 3; n.map(|x| x * b) }
fn not_arg() -> Maybe { Some(1).map(|x| x * 2) }
fn result(r: Result<i32, ()>) -> Result<i32, ()> { r.map(|x| x * 2) }
struct Example;
impl Example {
    fn nested(&self, n: Maybe) -> Maybe { { n.map(|x| x + 2) } }
}
#[allow(clippy::single_option_map)]
fn quiet(n: Maybe) -> Maybe { n.map(|x| x * 2) }
const OFFSET: i32 = 2;
fn with_constant(n: Maybe) -> Maybe { n.map(|x| x.saturating_add(OFFSET)) }
fn with_local(n: Maybe, b: i32) -> Maybe { n.map(|x| x.saturating_add(b)) }
fn main() {}
"""


def main():
    changed = SOURCE.replace('n.map(|x| x * 2)', 'n.map(inc)', 1)
    reversal(LINT, SOURCE, (3, 4, 15, 20), changed, (4, 15, 20))
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
