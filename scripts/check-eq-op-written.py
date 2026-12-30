"""Check written equal operands against the pinned compiler."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::eq_op"
SOURCE = """#![allow(dead_code)]
#![warn(clippy::eq_op)]
struct Pair<T>(T);

fn examples(left: Pair<u16>, right: Pair<u16>, values: Vec<u16>, a: u16, b: u16) {
    let _ = (2u8 as u16) ^ (2u8 as u16); // warn
    let _ = -(3i32) < -3; // warn
    let _ = 2 + 3 == 5; // warn
    let _ = a <= b && b >= a; // warn
    let _ = left.0 == (left).0; // warn
    let _ = [2, 3] != [2, 3]; // warn
    let _ = (2, 3) != (2, 3); // warn
    let _ = values != values; // warn
    let _ = (left.0 & left.0) == (left.0 & left.0); // nested
    let _ = 2 + 3 == 4;
    let _ = a < b && b < a;
    let _ = left.0 == right.0;
    let _ = [2, 3] != [3, 2];
    let _ = next() == next();
}
fn next() -> u16 { 0 }
fn generic<T: PartialEq>(left: Pair<T>, right: Pair<T>) {
    let _ = left.0 == right.0;
}

#[test]
fn tests_stay_quiet() {
    let _ = 1 + 1 == 2;
}
fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT}, test_target="main.rs")
    counts = Counter()
    for site, count in locations(expected).items():
        counts[site.line] += count
    marked = Counter()
    for line, code in enumerate(source.splitlines(), 1):
        if code.endswith("// warn"):
            marked[line] = 1
        elif code.endswith("// nested"):
            marked[line] = 3
    require("pinned written equal-operand cases", marked, counts)
    return expected


def main():
    changed_source = SOURCE.replace("left.0 == (left).0; // warn", "left.0 == right.0;", 1)
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        manifest = root / "Cargo.toml"
        manifest.write_text(manifest.read_text().replace("test=false", "test=true"))
        expected = expected_at(reference, SOURCE)
        changed_expected = expected_at(reference, changed_source)
        before = check(root, SOURCE, {LINT}, expected, clippy=True)
        after = check(root, changed_source, {LINT}, changed_expected, clippy=True)
        edits(root, (SOURCE, before), (changed_source, after), clippy=True)
    print("Pinned written equal operands and served reversal matched.")


if __name__ == "__main__":
    main()
