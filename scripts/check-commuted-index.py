"""Compare self-assignment commuted index controls with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package


LINT = "clippy::self_assignment"
NAMES = {LINT}
SOURCE = """#![allow(dead_code)]
#![warn(clippy::self_assignment)]

struct Offset(u32);
impl std::ops::Add<usize> for Offset {
    type Output = Self;
    fn add(self, _: usize) -> Self { self }
}

fn controls(mut values: [u8; 32], index: usize, different: usize) {
    values[index + 10] = values[10 + index]; // commuted
    values[index + 10] = values[11 + index]; // different offset
    values[index - 10] = values[10 - index]; // subtraction
    values[index + 10] = values[10 + different]; // different local
    values[index + 10] = values[10 + index]; // repeated same expression
    values[index + 10] = values[index + 10]; // exact index
}

fn repeated_calls(mut values: [u8; 32], next: fn() -> usize) {
    values[next() + 10] = values[10 + next()];
}

fn overloaded(mut values: [u8; 32], offset: Offset, index: usize) {
    values[(offset + index).0 as usize] = values[(offset + index).0 as usize];
}

fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, NAMES)
    marked = Counter((number, 5) for number, line in enumerate(source.splitlines(), 1)
                     if "// commuted" in line or "// exact index" in line)
    actual = Counter((site.line, site.column) for site in locations(expected).elements())
    require("pinned self-assignment control lines and columns", marked, actual)
    return expected


def main():
    changed = SOURCE.replace("values[index + 10] = values[10 + index]; // commuted",
                             "values[index + 10] = values[11 + index]; // commuted")
    with TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        reference.mkdir(exist_ok=True)
        original_expected = expected_at(reference, SOURCE)
        changed_expected = expected_at(reference, changed)
        for clippy in (False, True):
            original = check(root, SOURCE, NAMES, original_expected,
                             messages=True, clippy=clippy)
            replacement = check(root, changed, NAMES, changed_expected,
                                messages=True, clippy=clippy)
            edits(root, (SOURCE, original), (changed, replacement), clippy=clippy)


if __name__ == "__main__":
    main()
