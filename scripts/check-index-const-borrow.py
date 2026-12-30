"""Compare implicit Index borrows of original constants with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::borrow_interior_mutable_const"
SOURCE = """#![allow(dead_code, clippy::declare_interior_mutable_const)]
#![warn(clippy::borrow_interior_mutable_const)]
use std::{cell::Cell, ops::Index};

struct Reading(Option<Cell<u32>>, [u32; 2]);
impl Index<usize> for Reading {
    type Output = u32;
    fn index(&self, index: usize) -> &u32 {
        &self.1[index]
    }
}
const LIVE: Reading = Reading(Some(Cell::new(3)), [4, 8]);
const EMPTY: Reading = Reading(None, [4, 8]);
const ARRAY: [Option<Cell<u32>>; 2] = [None, Some(Cell::new(5))];

fn inspect() {
    let _ = &LIVE[0]; // index
    let _: u32 = LIVE[1]; // index
    let _ = &EMPTY[0];
    let local = LIVE;
    let _ = &local[0];
    let _ = &ARRAY[0];
    let _ = &ARRAY[1]; // array
}
fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        if line.endswith("// index"):
            marked[number, line.index("LIVE[") + 1] += 1
        elif line.endswith("// array"):
            marked[number, line.index("&ARRAY[") + 1] += 1
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line, site.column] += count
    require("pinned Index and builtin array starts", marked, actual)
    return expected


def main():
    edited = (SOURCE.replace("Some(Cell::new(3))", "None")
              .replace(" // index", ""))
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed = expected_at(reference, edited)
        original_report = check(root, SOURCE, {LINT}, expected, clippy=True)
        edited_report = check(root, edited, {LINT}, changed, clippy=True)
        edits(root, (SOURCE, original_report), (edited, edited_report), clippy=True)
    print("Pinned Index receiver borrows and served reversal matched.")


if __name__ == "__main__":
    main()
