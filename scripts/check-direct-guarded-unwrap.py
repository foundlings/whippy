"""Compare written direct guarded extraction with pinned Clippy."""
from collections import Counter
import tempfile
from pathlib import Path

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

REDUNDANT = "clippy::unnecessary_unwrap"
PANICKING = "clippy::panicking_unwrap"
LINTS = {REDUNDANT, PANICKING}
SOURCE = """#![warn(clippy::unnecessary_unwrap, clippy::panicking_unwrap)]
#![allow(dead_code)]

fn option(item: Option<u16>) {
    if item.is_none() {
        item.unwrap(); // panic
    } else {
        item.unwrap(); // warn
        item.expect("expected a payload"); // warn
    }
    let _ = || {
        if item.is_some() {
            _ = item.unwrap(); // warn
        } else {
            _ = item.unwrap(); // panic
        }
    };
}

fn result(item: Result<u16, u8>) {
    if item.is_ok() {
        item.expect("expected a value"); // warn
        item.unwrap_err(); // panic
    } else {
        item.unwrap_err(); // warn
        item.unwrap(); // panic
    }
    if item.is_err() {
        item.unwrap_err(); // warn
    } else {
        item.unwrap(); // warn
    }
}

struct Custom;
impl Custom {
    fn is_some(&self) -> bool { true }
    fn unwrap(&self) -> u8 { 7 }
}

fn unrelated(first: Option<u8>, second: Option<u8>, mut changed: Option<u8>) {
    if first.is_some() { second.unwrap(); }
    if changed.is_some() {
        changed = None;
        changed.unwrap();
    }
    let custom = Custom;
    if custom.is_some() { custom.unwrap(); }
}

fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, LINTS)
    marked = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        for suffix, lint in (("// warn", REDUNDANT), ("// panic", PANICKING)):
            if line.endswith(suffix):
                marked[lint, number, line.index("item.") + 1] += 1
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.lint, site.line, site.column] += count
    require("pinned original controls", marked, actual)
    return expected


def scan(root, source, expected):
    redundant = Counter({key: count for key, count in expected.items() if key[0].lint == REDUNDANT})
    report = check(root, source, {REDUNDANT}, redundant, messages=True, clippy=True)
    complementary = Counter(Finding(row["code"], row["path"], row["line"],
                                    row["column"], row["severity"])
                            for row in report["diagnostics"] if row["code"] == PANICKING)
    require("complementary panicking calls",
            Counter({site: count for site, count in locations(expected).items() if site.lint == PANICKING}),
            complementary)
    return report


def main():
    edited = SOURCE.replace("if item.is_err() {", "if true {", 1)
    start = edited.index("    if true {")
    end = edited.index("\n}\n", start)
    edited = edited[:start] + edited[start:end].replace(" // warn", "") + edited[end:]
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        edited_expected = expected_at(reference, edited)
        original = scan(root, SOURCE, expected)
        changed = scan(root, edited, edited_expected)
        edits(root, (SOURCE, original), (edited, changed), clippy=True)
    print("Pinned direct guarded extractions and served reversal matched.")


if __name__ == "__main__":
    main()
