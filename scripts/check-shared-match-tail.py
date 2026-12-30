"""Compare written match tails with pinned Clippy."""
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

fn constructor(flag: bool) -> Result<(), ()> {
    match flag { // shared
        true => { first(); Ok(()) }
        false => { second(); Ok(()) }
    }
}
fn outer(flag: bool, value: u32) -> u32 {
    match flag { // shared
        true => { first(); value }
        false => { second(); value }
    }
}
fn shadowed(flag: bool, value: u32) -> u32 {
    match (flag, value) {
        (true, value) => { first(); value }
        (false, value) => { second(); value }
    }
}
struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {}
}
fn guarded(flag: bool) -> u32 {
    match flag {
        true => { let _guard = Guard; first(); 7 }
        false => { second(); 7 }
    }
}
fn non_tail(flag: bool) -> u32 {
    let intermediate = match flag {
        true => { first(); 7 }
        false => { second(); 7 }
    };
    intermediate
}
fn expression_arm(flag: bool) -> u32 {
    match flag {
        true => { first(); 7 }
        false => 7,
    }
}
fn unit_tail(flag: bool) {
    match flag {
        true => { first(); () }
        false => { second(); () }
    }
}
fn empty_prefix(flag: bool) -> u32 {
    match flag {
        true => { 7 }
        false => { 7 }
    }
}
#[allow(clippy::branches_sharing_code)]
fn allowed(flag: bool) -> u32 {
    match flag {
        true => { first(); 7 }
        false => { second(); 7 }
    }
}
fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter((number, line.index("match ") + 1)
                     for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// shared"))
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line, site.column] += count
    require("pinned match tail starts", marked, actual)
    return expected


def main():
    edited = SOURCE.replace("match flag { // shared", "match flag {", 1)
    edited = edited.replace("false => { second(); Ok(()) }",
                            "false => { second(); Err(()) }", 1)
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed = expected_at(reference, edited)
        original_report = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        edited_report = check(root, edited, {LINT}, changed, messages=True, clippy=True)
        edits(root, (SOURCE, original_report), (edited, edited_report), clippy=True)
    print("Pinned match tail diagnostics and served reversal matched.")


if __name__ == "__main__":
    main()
