"""Compare borrows of definitely mutable constant products with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::borrow_interior_mutable_const"
SOURCE = """#![allow(dead_code, non_snake_case, const_item_interior_mutations, const_item_mutation, unconditional_panic)]
#![allow(clippy::declare_interior_mutable_const, clippy::out_of_bounds_indexing)]
#![warn(clippy::borrow_interior_mutable_const)]

use core::{cell::{Cell, UnsafeCell}, ops::Deref};

struct Wrap<T> { cell: (Cell<T>, u16), tag: u16 }
impl<T: Copy> Deref for Wrap<T> {
    type Target = Cell<T>;
    fn deref(&self) -> &Cell<T> { &self.cell.0 }
}
impl Wrap<u8> {
    const DATA: Self = Self { cell: (Cell::new(0), 0), tag: 9 };

    fn project() {
        let _ = &Self::DATA; // borrow &Self
        let _ = &Self::DATA.tag;
        let _ = &Self::DATA.cell; // borrow &Self
        let _ = &Self::DATA.cell.0; // borrow &Self
        let _ = &Self::DATA.cell.1;
        let _ = &*Self::DATA; // borrow *Self
        Self::DATA.set(2); // borrow Self
        (*Self::DATA).set(2); // borrow (
    }
}

fn scope() {
    {
        const SAMPLE: UnsafeCell<u8> = UnsafeCell::new(0);
        let _ = &SAMPLE; // borrow &SAMPLE
        let _ = SAMPLE.get(); // borrow SAMPLE
        let _ = SAMPLE.into_inner();
    }
    {
        const SAMPLE: Cell<u8> = Cell::new(0);
        let _ = &mut SAMPLE; // borrow &mut
        let LOCAL = SAMPLE;
        SAMPLE.swap(&LOCAL); // borrow SAMPLE
        let _ = &LOCAL;
    }
    {
        const SAMPLE: [(Cell<u8>, u16); 1] = [(Cell::new(0), 1)];
        let _ = &SAMPLE; // borrow &SAMPLE
        let _ = &SAMPLE[0]; // borrow &SAMPLE
        let _ = &SAMPLE[0].0; // borrow &SAMPLE
        SAMPLE[0].0.set(2); // borrow SAMPLE
        let _ = &SAMPLE[0].1;
        let _ = &SAMPLE[1];
    }
    {
        const SAMPLE: String = String::new();
        let _ = &SAMPLE;
        let _ = SAMPLE.len();
    }
    const EMPTY: [Cell<u8>; 0] = [];
    let _ = &EMPTY; // borrow &EMPTY
}

mod custom {
    pub struct Cell(u8);
    impl Cell {
        pub const fn new(input: u8) -> Self { Self(input) }
        pub fn get(&self) -> u8 { self.0 }
    }
    const CUSTOM: Cell = Cell::new(0);
    pub fn quiet() { let _ = &CUSTOM; let _ = CUSTOM.get(); }
}

const fn quiet_const() {
    const CELL: Cell<u8> = Cell::new(0);
    let _ = &CELL;
    let _ = &Wrap::DATA.tag;
}

fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter()
    for line, text in enumerate(source.splitlines(), 1):
        code, marker, prefix = text.partition("// borrow ")
        if marker:
            expression = code.replace("let _ = ", "")
            start = len(code) - len(code.lstrip())
            statement = code.strip()
            if statement.startswith("let _ = "):
                start += len("let _ = ")
            if prefix == "*Self":
                start += 1
            assert expression.lstrip().lstrip("&").startswith(prefix.lstrip("&"))
            marked[line, start + 1] += 1
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line, site.column] += count
    require("pinned constant borrow anchors", marked, actual)
    return expected


def main():
    edited = SOURCE.replace("let _ = &Self::DATA.cell; // borrow &Self", "let _ = &Self::DATA.tag;", 1)
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed_expected = expected_at(reference, edited)
        before = check(root, SOURCE, {LINT}, expected, clippy=True)
        after = check(root, edited, {LINT}, changed_expected, clippy=True)
        edits(root, (SOURCE, before), (edited, after), clippy=True)
    print("Pinned definitely mutable constant borrows and served reversal matched.")


if __name__ == "__main__":
    main()
