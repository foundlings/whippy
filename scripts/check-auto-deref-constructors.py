"""Compare constructor reference coercions with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::explicit_auto_deref"
SOURCE = """#![warn(clippy::explicit_auto_deref)]
#![allow(dead_code)]

struct Tuple<'a>(&'a str);
struct Record<'a> { field: &'a str }
struct GenericTuple<'a, T: ?Sized>(&'a T);
struct GenericRecord<'a, T: ?Sized> { field: &'a T }
enum Value<'a> {
    Tuple(&'a str),
    Record { field: &'a str },
}
impl<'a> Value<'a> {
    fn local(input: &'a String) {
        let _ = Self::Tuple(&**input); // deref
        let _ = Self::Record { field: &**input }; // deref
    }
}
fn known(input: String) {
    let _ = Tuple(&*input); // deref
    let _ = Record { field: &*input }; // deref
    let _ = Value::Tuple(&*input); // deref
    let _ = Value::Record { field: &*input }; // deref
    let _ = GenericTuple(&*input);
    let _ = GenericRecord { field: &*input };
}
fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter((number, line.index("&*") + 1)
                     for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// deref"))
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line, site.column] += count
    require("pinned constructor sites", marked, actual)
    return expected


def main():
    edited = SOURCE.replace("let _ = Tuple(&*input); // deref",
                            "let _ = GenericTuple(&*input);")
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed = expected_at(reference, edited)
        original = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        replacement = check(root, edited, {LINT}, changed, messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, replacement), clippy=True)
    print("Pinned constructor auto-dereferences and served reversal matched.")


if __name__ == "__main__":
    main()
