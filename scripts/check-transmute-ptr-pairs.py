"""Check typed pointer and reference transmutes against pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, package

LINT = "clippy::transmute_ptr_to_ptr"
MARKERS = {
    "raw": "transmute from a pointer to a pointer",
    "reference": "transmute from a reference to a reference",
}
SOURCE = """#![allow(dead_code, unsafe_op_in_unsafe_fn)]
#![warn(clippy::transmute_ptr_to_ptr)]

#[repr(transparent)]
struct Tuple(*const u16);
#[repr(transparent)]
struct Record { value: *const u16 }

mod external {
    #[repr(transparent)]
    pub struct Hidden(*const u16);
}

macro_rules! identity { ($value:expr) => { $value }; }

unsafe fn raw(input: *const u16) {
    let _: *const i16 = std::mem::transmute(input); // raw
    let _: *mut u16 = std::mem::transmute(input); // raw
    let _: *const u16 = std::mem::transmute(input);
    let _: *const i16 = std::mem::transmute(identity!(input)); // raw
}

unsafe fn wrappers(input: *const u16, hidden: external::Hidden) {
    let _: *const i16 = std::mem::transmute(Tuple(input)); // raw
    let _: *const i16 = std::mem::transmute(Record { value: input }); // raw
    let _: *const i16 = std::mem::transmute(hidden);
}

unsafe fn references(input: &u16, mutable: &mut u16, bytes: &[u8]) {
    let _: &i16 = std::mem::transmute(input); // reference
    let _: &mut i16 = std::mem::transmute(mutable); // reference
    let _: &str = std::mem::transmute(bytes);
}

const unsafe fn in_const(input: &u16) -> &i16 {
    std::mem::transmute(input)
}

mod custom {
    pub fn transmute<T>(_: T) -> *const i16 { std::ptr::null() }
}
fn quiet(input: *const u16) { let _: *const i16 = custom::transmute(input); }
fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter()
    for line_number, line in enumerate(source.splitlines(), 1):
        code, marker, category = line.partition("// ")
        if marker:
            marked[line_number, code.index("std::mem::transmute") + 1, MARKERS[category]] += 1
    actual = Counter()
    for (site, message), count in expected.items():
        actual[site.line, site.column, message] += count
    require("pinned pointer and reference branch diagnostics", marked, actual)
    return expected


def main():
    edited = SOURCE.replace("std::mem::transmute(input); // raw", "input.cast();", 1)
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        reference = Path(directory).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed_expected = expected_at(reference, edited)
        original = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        changed = check(root, edited, {LINT}, changed_expected, messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, changed), clippy=True)
    print("Pinned pointer and reference transmute pairs and served reversal matched.")


if __name__ == "__main__":
    main()
