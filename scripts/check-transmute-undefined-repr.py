"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::transmute_undefined_repr"
SOURCE = """#![warn(clippy::transmute_undefined_repr)]
use std::mem::transmute;
struct Pair<A,B>(A,B);
struct Wrap<T>(T);
#[repr(C)]
struct Stable<A,B>(A,B);
fn a(x: Pair<u32, i32>) -> Stable<u32, i32> { unsafe { transmute(x) } }
fn b(x: Stable<u32, i32>) -> Pair<u32, i32> { unsafe { transmute(x) } }
fn c(x: Wrap<Pair<u32, i32>>) -> Pair<u32, f32> { unsafe { transmute(x) } }
fn d(x: &Pair<u32, f32>) -> Wrap<&Pair<u32, i32>> { unsafe { transmute(x) } }
#[allow(clippy::transmute_undefined_repr)]
fn quiet(x: Pair<u32, i32>) -> Stable<u32, i32> { unsafe { transmute(x) } }
fn same(x: Wrap<Pair<u32, i32>>) -> Pair<u32, i32> { unsafe { transmute(x) } }
fn ordered(x: Stable<u32, i32>) -> Stable<u32, f32> { unsafe { transmute(x) } }
fn main() {}
"""


def main():
    changed = SOURCE.replace('fn a(', '#[allow(clippy::transmute_undefined_repr)] fn a(')
    reversal(LINT, SOURCE, (7, 8, 9, 10), changed, (8, 9, 10), applicability=None)
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
