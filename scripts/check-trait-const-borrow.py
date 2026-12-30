"""Compare selected trait constant values and overrides with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::borrow_interior_mutable_const"
SOURCE = """#![allow(dead_code, clippy::declare_interior_mutable_const)]
#![warn(clippy::borrow_interior_mutable_const)]

use std::cell::Cell;

trait Fill {
    const SAMPLE: Option<Cell<u32>> = Some(Cell::new(8));
}
struct DefaultFill;
struct EmptyFill;
impl Fill for DefaultFill {}
impl Fill for EmptyFill {
    const SAMPLE: Option<Cell<u32>> = None;
}

trait Other {
    const SAMPLE: Option<Cell<u32>> = None;
}
impl Other for DefaultFill {}

trait Start {
    const SEED: Self;
}
impl<T: Copy> Start for Cell<Option<T>> {
    const SEED: Self = Cell::new(None);
}
trait Generic<T: Copy> {
    type Product: Start;
    const SAMPLE: Option<Self::Product> = Some(Self::Product::SEED);
}
struct Populated;
struct Empty;
impl<T: Copy> Generic<T> for Populated {
    type Product = Cell<Option<T>>;
}
impl<T: Copy> Generic<T> for Empty {
    type Product = Cell<Option<T>>;
    const SAMPLE: Option<Self::Product> = None;
}

fn simple() {
    let _ = &<DefaultFill as Fill>::SAMPLE; // borrow
    let _ = &EmptyFill::SAMPLE;
    let _ = &<DefaultFill as Other>::SAMPLE;
}

fn implicit() {
    use implicit_only::{Source, Wrapper};
    let _ = &Wrapper::SAMPLE; // borrow
}
mod implicit_only {
    use std::cell::Cell;
    pub struct Wrapper;
    pub trait Source {
        const SAMPLE: Option<Cell<u32>> = Some(Cell::new(4));
    }
    impl Source for Wrapper {}
}

fn generic<T: Copy>() {
    let _ = &<Populated as Generic<T>>::SAMPLE; // borrow
    let _ = &<Empty as Generic<T>>::SAMPLE;
}

fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter((number, line.index("&") + 1)
                     for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// borrow"))
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line, site.column] += count
    require("pinned trait constant borrow locations", marked, actual)
    return expected


def main():
    edited = SOURCE.replace(
        "impl Fill for DefaultFill {}",
        "impl Fill for DefaultFill { const SAMPLE: Option<Cell<u32>> = None; }",
    ).replace(
        "&<DefaultFill as Fill>::SAMPLE; // borrow", "&<DefaultFill as Fill>::SAMPLE;"
    )
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed = expected_at(reference, edited)
        original_report = check(root, SOURCE, {LINT}, expected, clippy=True)
        edited_report = check(root, edited, {LINT}, changed, clippy=True)
        edits(root, (SOURCE, original_report), (edited, edited_report), clippy=True)
    print("Pinned trait constant values and served reversal matched.")


if __name__ == "__main__":
    main()
