"""Compare borrowed-loop adapter diagnostics with pinned Clippy."""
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

struct Custom;
impl Custom {
    fn iter(&self) -> &Self { self }
    fn cloned(&self) -> std::iter::Empty<String> { std::iter::empty() }
}

fn scan(words: &[String], counts: &[(String, u32)], bytes: &[u8], custom: Custom) {
    for item in words.iter().cloned() { // borrow
        read(&item);
    }
    for (label, count) in counts.iter().cloned() { // borrow
        println!("{}", label.len());
        println!("{count}");
    }
    for byte in bytes.iter().copied() { // borrow
        println!("{byte}");
    }
    for item in words.iter().cloned() {
        consume(item);
    }
    for mut item in words.iter().cloned() {
        item.push('x');
    }
    for item in custom.iter().cloned() {
        read(&item);
    }
    for item in words.iter().cloned() { // borrow
        read(&item);
        let item = String::new();
        consume(item);
    }
}

fn changes_source(mut words: &[String]) {
    for item in words.iter().cloned() {
        read(&item);
        words = &[];
        println!("{}", words.len());
    }
}

fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter((number, line.index(" in ") + len(" in ") + 1)
                     for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// borrow"))
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line, site.column] += count
    require("pinned borrowed-loop adapter sites", marked, actual)
    return expected


def main():
    edited = SOURCE.replace(
        "for item in words.iter().cloned() { // borrow\n        read(&item);",
        "for item in words.iter().cloned() {\n        consume(item);",
        1,
    )
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed = expected_at(reference, edited)
        original = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        replacement = check(root, edited, {LINT}, changed, messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, replacement), clippy=True)
    print("Pinned borrowed-loop adapter diagnostics and served reversal matched.")


if __name__ == "__main__":
    main()
