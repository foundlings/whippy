"""Compare bounded indexed copy and clone loops with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::manual_memcpy"
SOURCE = """#![warn(clippy::manual_memcpy)]
#![allow(dead_code, clippy::reversed_empty_ranges, clippy::for_unbounded_range)]

fn copies(src: &[u16], dst: &mut [u16], other: &mut [u16], offset: usize) {
    for index in 1..8 { // warn
        dst[index + 1] = src[index - 1];
    }
    for index in 0..=4 { // warn
        dst[index] = src[index + offset];
        other[index] = src[index];
    }
    #[allow(clippy::identity_op)]
    for index in 0..0 { // warn
        dst[index] = src[index];
    }
}
fn collections() {
    let src = vec![0, 1, 2, 3, 4];
    let mut dst = vec![1, 2, 3, 4, 5];
    for index in 1..src.len() { // warn
        dst[index] = src[index];
    }
    let matrix = [[3; 5]; 2];
    let mut row = [0; 5];
    for index in 0..5 { // warn
        row[index] = matrix[1][index];
    }
}
fn clones(src: &[String], dst: &mut [String]) {
    for index in 0..src.len() { // warn
        dst[index] = src[index].clone();
    }
}

struct Wrapped([u16; 8]);
impl std::ops::Index<usize> for Wrapped {
    type Output = u16;
    fn index(&self, i: usize) -> &u16 { &self.0[i] }
}
fn quiet(src: &mut [u16], dst: &mut [u16], wrapped: Wrapped) {
    for index in 0..4 { dst[index] = src[4 - index]; }
    for index in 0..4 { dst[index] = src[index + index]; }
    for index in 0..4 { dst[index] = dst[index + 1]; }
    for index in 0..4 { dst[index] = wrapped[index]; }
    for index in 0..4 { dst[index] = src[index]; src[index] = 0; }
    for index in 0..src.len() { dst[index] = src[index]; if dst[index] > 8 { break; } }
    for index in 0.. { dst[index] = src[index]; }
}
fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter((number, line.index("for index") + 1)
                     for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// warn"))
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line, site.column] += count
    require("pinned copy locations", marked, actual)
    return expected


def main():
    edited = SOURCE.replace("1..8 { // warn", "1..8 {", 1)
    edited = edited.replace("dst[index + 1] = src[index - 1];", "dst[index + 1] = src[8 - index];", 1)
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        edited_expected = expected_at(reference, edited)
        initial = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        changed = check(root, edited, {LINT}, edited_expected, messages=True, clippy=True)
        edits(root, (SOURCE, initial), (edited, changed), clippy=True)
    print("Pinned indexed copy and clone loops and served reversal matched.")


if __name__ == "__main__":
    main()
