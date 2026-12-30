"""Compare borrows of active constant product values with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::borrow_interior_mutable_const"
SOURCE = """#![allow(dead_code, unconditional_panic, clippy::declare_interior_mutable_const)]
#![allow(clippy::out_of_bounds_indexing)]
#![warn(clippy::borrow_interior_mutable_const)]
use std::cell::Cell;
mod values;

type Slot = Option<Cell<i32>>;
struct Frame([Slot; 2], Slot);
const FRAME: Frame = Frame([None, Some(Cell::new(7))], None);
const EMPTY: [Slot; 2] = [None, None];
const ROW: [Slot; 2] = [None, Some(Cell::new(9))];

struct Wrapper(Slot);
struct Duo<T>(T, T);
type Alias = Duo<Wrapper>;
impl Wrapper {
    const PAIR: Alias = Duo(Self(None), Self(Some(Cell::new(1))));
}

mod shadow {
    use super::Slot;
    #[allow(non_snake_case)]
    const fn Some(_: i32) -> Slot { None }
    const EMPTY: [Slot; 1] = [Some(2)];
    pub fn quiet() { let _ = &EMPTY[0]; }
}

fn check(index: usize) {
    let _ = &FRAME; // borrow
    let _ = &FRAME.0[0];
    let _ = &FRAME.0[1]; // borrow
    let _ = &FRAME.1;
    let _ = &EMPTY[index];
    let _ = &ROW[0];
    let _ = &ROW[1]; // borrow
    let _ = &ROW[2];
    let _ = &ROW[index]; // borrow
    let _ = &Wrapper::PAIR; // borrow
    let _ = &Wrapper::PAIR.0;
    let _ = &Wrapper::PAIR.1; // borrow
    let _ = &values::IMPORTED[1]; // borrow
    let _ = &values::IMPORTED[0];
}
fn main() {}
"""


VALUES = """use std::cell::Cell;
pub const IMPORTED: [Option<Cell<i32>>; 2] = [None, Some(Cell::new(4))];
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT}, modules=("values.rs",))
    marked = Counter((number, line.index("&") + 1)
                     for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// borrow"))
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line, site.column] += count
    require("pinned active product borrow locations", marked, actual)
    return expected


def main():
    edited = (SOURCE
              .replace("Some(Cell::new(9))", "None")
              .replace("&ROW[1]; // borrow", "&ROW[1];")
              .replace("&ROW[index]; // borrow", "&ROW[index];"))
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        for folder in (reference, root):
            (folder / "values.rs").write_text(VALUES)
        expected = expected_at(reference, SOURCE)
        changed = expected_at(reference, edited)
        original_report = check(root, SOURCE, {LINT}, expected, clippy=True)
        edited_report = check(root, edited, {LINT}, changed, clippy=True)
        edits(root, (SOURCE, original_report), (edited, edited_report), clippy=True)
    print("Pinned active product borrows and served reversal matched.")


if __name__ == "__main__":
    main()
