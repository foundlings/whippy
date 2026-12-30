"""Compare written shared if branches with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::branches_sharing_code"
SOURCE = """#![warn(clippy::branches_sharing_code)]
#![allow(dead_code)]
fn first() {}
fn second() {}
fn shared() {}

fn prefix(flag: bool) {
    if flag { // shared
        shared();
        first();
    } else {
        shared();
        second();
    }
}
fn suffix(flag: bool) {
    if flag {
        first();
        shared();
    } else {
        second();
        shared(); // shared
    }
}
fn both(flag: bool, other: bool) {
    if flag { // shared
        shared();
        first();
        shared();
    } else if other {
        shared();
        second();
        shared();
    } else {
        shared();
        first();
        second();
        shared();
    }
}
fn incomplete(flag: bool, other: bool) {
    if flag {
        shared();
        first();
    } else if other {
        shared();
        second();
    }
}
fn different_types(flag: bool) {
    if flag {
        let mut values = Vec::new();
        values.push(0u8);
    } else {
        let mut values = Vec::new();
        values.push("");
    }
}
fn condition_input(mut flag: bool) -> bool {
    if flag {
        flag = false;
        first();
    } else {
        flag = false;
        second();
    }
    flag
}
struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {}
}
fn ordered_drop(flag: bool) {
    if flag {
        let _guard = Guard;
        first();
    } else {
        let _guard = Guard;
        second();
    }
}
#[allow(clippy::branches_sharing_code)]
fn suppressed(flag: bool) {
    if flag {
        shared();
        first();
    } else {
        shared();
        second();
    }
}
fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter(number for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// shared"))
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line] += count
    require("pinned shared branch lines", marked, actual)
    return expected


def main():
    edited = SOURCE.replace("if flag { // shared", "if flag {", 1)
    edited = edited.replace("        shared();\n        first();",
                            "        second();\n        first();", 1)
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed = expected_at(reference, edited)
        original_report = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        edited_report = check(root, edited, {LINT}, changed, messages=True, clippy=True)
        edits(root, (SOURCE, original_report), (edited, edited_report), clippy=True)
    print("Pinned shared if diagnostics and served reversal matched.")


if __name__ == "__main__":
    main()
