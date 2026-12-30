"""Compare indexed loops with trailing, unit-step counters against pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::manual_memcpy"
SOURCE = """#![warn(clippy::manual_memcpy)]
#![allow(dead_code)]

fn transfers(src: &[u16], dst: &mut [u16], extra: &mut [u16]) {
    let mut read = 4;
    for index in 2..src.len() { // warn
        dst[index] = src[read - 2];
        read += 1;
    }

    let mut first = 2;
    let mut second = 6;
    for index in 0..src.len() { // warn
        dst[first] = src[index];
        extra[second] = src[index];
        first += 1;
        second += 1;
    }

    let mut write = 0;
    for index in 1..src.len() { // warn
        dst[write] = src[index];
        write += 1
    }
}

fn quiet(src: &[u16], dst: &mut [u16]) {
    let mut early = 0;
    for index in 0..src.len() {
        early += 1;
        dst[early] = src[index];
    }

    let mut skipped = 0;
    for index in 0..src.len() {
        dst[skipped] = src[index];
        skipped += 2;
    }

    let mut repeated = 0;
    for index in 0..src.len() {
        dst[repeated] = src[index];
        repeated += 1;
        repeated += 1;
    }

    let mut overwritten = 0;
    for index in 0..src.len() {
        dst[overwritten] = src[index];
        overwritten = index;
        overwritten += 1;
    }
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
    require("pinned counter locations", marked, actual)
    return expected


def main():
    edited = SOURCE.replace("2..src.len() { // warn", "2..src.len() {", 1)
    edited = edited.replace("read += 1;", "read += 2;", 1)
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        edited_expected = expected_at(reference, edited)
        initial = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        changed = check(root, edited, {LINT}, edited_expected, messages=True, clippy=True)
        edits(root, (SOURCE, initial), (edited, changed), clippy=True)
    print("Pinned counter-driven copies and served reversal matched.")


if __name__ == "__main__":
    main()
