"""Compare checked extraction through standard borrow adapters with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package

REDUNDANT = "clippy::unnecessary_unwrap"
PANICKING = "clippy::panicking_unwrap"
LINTS = {REDUNDANT, PANICKING}
SOURCE = """#![warn(clippy::unnecessary_unwrap, clippy::panicking_unwrap)]
#![allow(dead_code)]
fn options(mut item: Option<u8>) {
    if item.is_some() {
        item.as_ref().unwrap(); // redundant
    } else {
        item.as_mut().unwrap(); // panicking
    }
    if item.is_some() {
        let _ = item.as_mut().unwrap(); // redundant
    } else {
        let _ = item.as_ref().unwrap(); // panicking
    }
}
fn results(mut item: Result<u8, u8>) {
    if item.is_ok() {
        let _keep = 1;
        item.as_ref().unwrap(); // redundant
    } else {
        item.as_mut().unwrap(); // panicking
    }
    if item.is_ok() {
        item.as_mut().unwrap(); // redundant
    } else {
        item.as_ref().unwrap(); // panicking
    }
}
struct Custom;
impl Custom {
    fn is_some(&self) -> bool { true }
    fn as_ref(&self) -> Option<u8> { Some(1) }
}
fn unrelated(first: Option<u8>, second: Option<u8>, mut changed: Option<u8>) {
    if first.is_some() { second.as_ref().unwrap(); }
    if changed.is_some() {
        changed = None;
        changed.as_mut().unwrap();
    }
    let custom = Custom;
    if custom.is_some() { custom.as_ref().unwrap(); }
}
fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, LINTS)
    wanted = Counter()
    for index, line in enumerate(source.splitlines(), 1):
        for label, lint in (("redundant", REDUNDANT), ("panicking", PANICKING)):
            if line.endswith("// " + label):
                wanted[lint, index, line.index("item.as_") + 1] += 1
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.lint, site.line, site.column] += count
    if wanted != actual:
        raise ValueError((wanted - actual, actual - wanted))
    return expected


def main():
    # Remove one variant guard while leaving the other three guards intact.
    edited = SOURCE.replace("if item.is_some() {", "if true {", 1)
    edited = edited.replace("; // redundant", ";", 1).replace("; // panicking", ";", 1)
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        edited_expected = expected_at(reference, edited)
        original = check(root, SOURCE, LINTS, expected, messages=True, clippy=True)
        changed = check(root, edited, LINTS, edited_expected, messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, changed), clippy=True)
    print("Pinned guarded borrow adapters and served reversal matched.")


if __name__ == "__main__":
    main()
