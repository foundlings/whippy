"""Compare ownership diagnostics in single opaque return paths."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::unnecessary_to_owned"
SOURCE = """#![warn(clippy::unnecessary_to_owned)]
#![allow(dead_code)]

fn carry<T: AsRef<str>>(value: T) -> T {
    value
}

fn exposed() -> impl AsRef<str> {
    carry("persistent".to_string()) // borrow
}

fn alternate(choice: bool) -> impl AsRef<str> {
    if choice {
        return String::from("alternate");
    }
    carry("persistent".to_string())
}

fn concrete() -> String {
    carry("persistent".to_string())
}

fn storage() -> String {
    let mut result: String = String::new();
    if result.is_empty() {
        result = carry("persistent".to_string());
    }
    result
}

fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    actual = Counter(site.line for site in locations(expected).elements())
    marked = Counter(number for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// borrow"))
    require("pinned opaque return lines", marked, actual)
    return expected


def main():
    edited = SOURCE.replace('carry("persistent".to_string()) // borrow',
                            'carry("persistent")')
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed = expected_at(reference, edited)
        original = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        replacement = check(root, edited, {LINT}, changed, messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, replacement), clippy=True)


if __name__ == "__main__":
    main()
