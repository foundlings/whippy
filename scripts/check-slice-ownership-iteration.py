"""Compare unnecessary slice ownership during iteration with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::unnecessary_to_owned"
SOURCE = """#![warn(clippy::unnecessary_to_owned)]
#![allow(dead_code)]

fn read(_: &String) {}
fn consume(_: String) {}
fn make() -> Vec<String> { Vec::new() }

struct Custom;
struct CustomOwned;
impl Custom {
    fn to_vec(&self) -> CustomOwned { CustomOwned }
}
impl CustomOwned {
    fn into_iter(self) {}
}

fn scan(values: &[String], custom: Custom) {
    let _ = values.to_vec().into_iter(); // values
    let _ = values.to_owned().into_iter(); // values
    let _ = IntoIterator::into_iter(values.to_vec()); // IntoIterator
    let _ = IntoIterator::into_iter(values.to_owned()); // IntoIterator
    for element in values.to_vec() { // values
        read(&element);
    }
    for element in values.to_vec() { // values
        consume(element);
    }
    custom.to_vec().into_iter();
    let _ = make().as_slice().to_vec().into_iter();
    let _: std::vec::IntoIter<String> = Vec::from(values).into_iter();
}
fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        code, sep, anchor = line.partition(" // ")
        if sep:
            marked[number, code.index(anchor) + 1] += 1
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line, site.column] += count
    require("pinned ownership iteration sites", marked, actual)
    return expected


def main():
    edited = SOURCE.replace("for element in values.to_vec() { // values",
                            "for element in values {", 1).replace(
        "        read(&element);", "        read(element);", 1
    )
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed = expected_at(reference, edited)
        original = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        replacement = check(root, edited, {LINT}, changed, messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, replacement), clippy=True)
    print("Pinned unnecessary slice ownership and served reversal matched.")


if __name__ == "__main__":
    main()
