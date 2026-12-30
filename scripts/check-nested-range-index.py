"""Compare nested range index diagnostics with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::needless_range_loop"
SOURCE = """#![warn(clippy::needless_range_loop)]
#![allow(dead_code)]

struct Custom([u8; 4]);

impl std::ops::Index<usize> for Custom {
    type Output = u8;
    fn index(&self, index: usize) -> &u8 { &self.0[index] }
}

fn main() {
    let values = [[0u8; 4]; 4];
    for index in 1..3 { // loop
        let _ = values[0][index];
    }
    for index in 1..3 { // loop
        let _ = values[index][0];
    }
    for index in 1..3 { // loop
        let _ = values[index][index];
    }
    let mut matrix = vec![vec![false; 4]; 4];
    for index in 1..3 { // loop
        matrix[index][index] = true;
    }
    let mut rows = [[1u8; 4]; 4];
    for index in 1..3 {
        rows[1][index] = rows[0][index];
    }
    for index in 1..3 {
        rows[2][index] = rows[0][index] + rows[1][index];
    }
    let other = [0usize; 4];
    for index in 1..3 {
        let _ = values[index][other[index]];
    }
    let custom = Custom([1, 2, 3, 4]);
    for index in 1..3 {
        let _ = custom[index];
    }
}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    actual = Counter(site.line for site in locations(expected).elements())
    marked = Counter(number for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// loop"))
    require("pinned nested loop lines", marked, actual)
    return expected


def main():
    edited = SOURCE.replace('for index in 1..3 { // loop\n        let _ = values[0][index];',
                            'for index in 1..3 {\n        let _ = values[0][index % 2];')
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
