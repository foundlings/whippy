"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::uninhabited_references"
SOURCE = """#![warn(clippy::uninhabited_references)]
use std::convert::Infallible as Empty;
enum Void {}
fn impossible() -> &'static Empty { loop {} }
fn also() -> &'static mut Void { loop {} }
fn read(x: &Empty) { let _ = *x; }
fn ordinary(x: &u32) -> &u32 { let _ = *x; x }
fn possible() -> Option<&'static Empty> { None }
#[allow(clippy::uninhabited_references)]
fn quiet() -> &'static Empty { loop {} }
fn main() {}
"""


def main():
    changed = SOURCE.replace('let _ = *x;', 'let _ = x;', 1)
    reversal(LINT, SOURCE, (4, 5, 6), changed, (4, 5), applicability=None)
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
