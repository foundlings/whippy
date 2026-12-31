"""Compare guarded Option field panics with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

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
    if pair.0.is_none() {
        pair.1 = None;
        pair.0.unwrap(); // panic tuple sibling
    }
    if record.inner.value.is_none() {
        record.inner.sibling = None;
        record.inner.value.unwrap(); // panic inner sibling
    }
    if record.inner.value.is_none() {
        record.sibling = Some(2);
        record.inner.value.unwrap(); // panic outer sibling
    }
    if record.value.is_none() { record.sibling.unwrap(); }
    let _ = || {
        if record.value.is_none() {
            record.value.unwrap(); // panic closure
        }
    };
}
struct Custom;
impl Custom {
    fn is_none(&self) -> bool { false }
    fn unwrap(&self) -> u8 { 0 }
}
struct Fake { value: Custom }
fn custom(fake: Fake) {
    if fake.value.is_none() { fake.value.unwrap(); }
}
fn shadow(record: Record, replacement: Record) {
    if record.value.is_none() {
        let record = replacement;
        record.value.unwrap();
    }
}
fn root(mut record: Record, replacement: Record) {
    if record.inner.value.is_none() {
        record = replacement;
        record.inner.value.unwrap();
    }
}
fn prefix(mut record: Record, replacement: Inner) {
    if record.inner.value.is_none() {
        record.inner = replacement;
        record.inner.value.unwrap();
    }
}
fn main() {}
"""
EDIT = SOURCE.replace("record.sibling = None;", "record.value = None;", 1)


def expected_at(reference, source):
    expected = driver(reference, source, {PANICKING})
    marked = Counter(
        Finding(PANICKING, "main.rs", number, len(line) - len(line.lstrip()) + 1, "warning")
        for number, line in enumerate(source.splitlines(), 1)
        if "// panic" in line and (source == SOURCE or "// panic sibling write" not in line)
    )
    require("pinned field panic controls", marked, locations(expected))
    return expected


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        before, after = (expected_at(reference, source) for source in (SOURCE, EDIT))
        for clippy in (False, True):
            original = check(root, SOURCE, {PANICKING}, before, messages=True, clippy=clippy)
            changed = check(root, EDIT, {PANICKING}, after, messages=True, clippy=clippy)
            edits(root, (SOURCE, original), (EDIT, changed), clippy=clippy)
    print("Guarded field extractions and sibling edit reversals matched in both profiles")


if __name__ == "__main__":
    main()
