"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::same_length_and_capacity"
SOURCE = """#![warn(clippy::same_length_and_capacity)]
use std::vec::Vec as Bytes;
struct Local;
impl Local { fn from_raw_parts(_: *mut u8, _: usize, _: usize) {} }
fn raw(ptr: *mut u8, len: usize, capacity: usize) {
    unsafe {
        let _ = Bytes::from_raw_parts(ptr, len, len);
        let _ = String::from_raw_parts(ptr, len, len);
        let _ = Vec::from_raw_parts(ptr, len, capacity);
        let _ = Vec::from_raw_parts(ptr, 4, 4);
        let _ = Vec::from_raw_parts(ptr, len + 1, len + 1);
        let _ = Vec::from_raw_parts(ptr, next(), next());
    }
    Local::from_raw_parts(ptr, len, len);
}
fn next() -> usize { 4 }
#[allow(clippy::same_length_and_capacity)]
fn quiet(p: *mut u8, n: usize) { unsafe { let _ = Vec::from_raw_parts(p, n, n); } }
fn main() {}
"""


def main():
    changed = SOURCE.replace('Bytes::from_raw_parts(ptr, len, len)', 'Bytes::from_raw_parts(ptr, len, capacity)', 1)
    reversal(LINT, SOURCE, (7, 8, 10, 11), changed, (8, 10, 11))
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
