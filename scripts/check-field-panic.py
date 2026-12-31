"""Compare guarded Option field panics with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package

PANICKING = "clippy::panicking_unwrap"
SOURCE = """#![warn(clippy::panicking_unwrap)]
#![allow(dead_code)]
struct Inner { value: Option<u8>, sibling: Option<u8> }
struct Record { value: Option<u8>, sibling: Option<u8>, inner: Inner }
struct Pair(Option<u8>, Option<u8>);
fn controls(mut record: Record, mut pair: Pair) {
    if record.value.is_none() {
        record.value.unwrap(); // panic named
    }
    if record.value.is_some() {
        record.value.unwrap();
    } else {
        record.value.unwrap(); // panic else
    }
    if record.inner.value.is_none() {
        record.inner.value.unwrap(); // panic nested
    }
    if pair.0.is_none() {
        pair.0.unwrap(); // panic tuple
    }
    if record.value.is_none() {
        record.sibling = None;
        record.value.unwrap(); // panic sibling write
    }
    if record.value.is_none() {
        record.value = Some(1);
        record.value.unwrap();
    }
    if record.value.is_none() {
        let other = Record { value: None, sibling: None, inner: Inner { value: None, sibling: None } };
        other.value.unwrap();
    }
    let _ = || { if record.value.is_none() { record.value.unwrap(); // panic closure
    } };
}
fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {PANICKING})
    marked = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        if "// panic" in line:
            marked[PANICKING, number, line.index("record.") + 1 if "record." in line else line.index("pair.") + 1] += 1
    actual = Counter({(site.lint, site.line, site.column): count
                      for site, count in locations(expected).items()})
    if marked != actual:
        raise ValueError(("pinned field panic controls", marked - actual, actual - marked))
    return expected


def scan(root, source, expected):
    return check(root, source, {PANICKING}, expected, messages=True, clippy=True)


def main():
    edited = SOURCE.replace("record.sibling = None;", "record.value = None;", 1)
    edited = edited.replace(" // panic sibling write", "", 1)
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed_expected = expected_at(reference, edited)
        original = scan(root, SOURCE, expected)
        changed = scan(root, edited, changed_expected)
        edits(root, (SOURCE, original), (edited, changed), clippy=True)
    print("Guarded field panics and served mutation reversal matched.")


if __name__ == "__main__":
    main()
