"""Compare written constructor patterns with the pinned use_self lint."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::use_self"
SOURCE = """#![warn(clippy::use_self)]
#![allow(dead_code)]

enum Sample {
    Empty,
    Number(u8),
    Record { value: u8 },
}

impl Sample {
    #[clippy::msrv = "1.37"]
    fn read(&self) -> u8 {
        match self {
            Sample::Empty => 0, // warn
            crate::Sample::Number(value) => *value, // warn
            Sample::Record { value } => *value, // warn
        }
    }

    #[clippy::msrv = "1.36"]
    fn old(&self) {
        if let Sample::Empty = self {}
    }

    fn already_short(&self) {
        use Sample::Empty;
        if let Empty = self {}
        if let Self::Empty = self {}
    }

    fn nested(&self) {
        fn separate(item: &Sample) {
            if let Sample::Empty = item {}
        }
    }
}

struct Wrapper<T>(T);
impl Wrapper<u8> {
    fn value(&self, other: &Wrapper<u16>) {
        let Wrapper(value) = self; // warn
        let Wrapper(other_value) = other;
        let _ = (value, other_value);
    }
}

fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    pattern_starts = ("Sample::", "crate::Sample::", "let Wrapper(")
    marked = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        if line.endswith("// warn"):
            start = next(prefix for prefix in pattern_starts if line.lstrip().startswith(prefix))
            column = len(line) - len(line.lstrip()) + 1
            marked[number, column + (4 if start.startswith("let ") else 0)] += 1
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line, site.column] += count
    require("pinned use_self pattern locations", marked, actual)
    return expected


def main():
    edited = SOURCE.replace("Sample::Empty => 0, // warn", "Self::Empty => 0,", 1)
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed_expected = expected_at(reference, edited)
        initial = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        changed = check(root, edited, {LINT}, changed_expected, messages=True, clippy=True)
        edits(root, (SOURCE, initial), (edited, changed), clippy=True)
    print("Pinned use_self patterns and served reversal matched.")


if __name__ == "__main__":
    main()
