"""Compare standard Result boolean variant queries with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

NAMES = {"clippy::unnecessary_map_or"}
SOURCE = """#![allow(dead_code)]
#![warn(clippy::unnecessary_map_or)]
const YES: bool = true;
const NO: bool = false;
fn used(value: i32) -> bool { value > 4 }
struct Custom;
impl Custom { fn map_or(self, _: bool, _: impl FnOnce(i32) -> bool) -> bool { false } }
struct Droppy;
impl Drop for Droppy { fn drop(&mut self) {} }
macro_rules! generated { ($result:expr) => { $result.map_or(false, |_| true) }; }
fn positive(result: Result<i32, i32>) {
    let first = result.map_or(false, |_| true); // positive
    let second = result.map_or(NO, |_: i32| YES); // positive
    let third = result.map_or_else(|_| false, |_| true); // positive
    let fourth = result.map_or_else(|_| YES, |_: i32| NO); // positive
    let _ = (first, second, third, fourth);
}
fn significant_drop(result: Result<Droppy, Droppy>) {
    let _ = result.map_or(false, |_| true); // positive
}
fn negative(result: Result<i32, i32>, custom: Custom) {
    let same = result.map_or_else(|_| false, |_| false);
    let payload = result.map_or_else(|value| used(value), |_| true);
    let custom = custom.map_or(false, |_| true);
    let _ = (same, payload, custom, generated!(result));
}
fn main() {}
"""
EDITED = SOURCE.replace(
    "let first = result.map_or(false, |_| true);",
    "let first = result.map_or_else(|_| false, |_| false);",
)


def primary_positions(source):
    return Counter(
        (line_number, line.index("map_or") + 1)
        for line_number, line in enumerate(source.splitlines(), 1)
        if "// positive" in line
    )


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        root = package(Path(directory))
        expected = driver(root.parent, SOURCE, NAMES)
        changed_expected = driver(root.parent, EDITED, NAMES)
        wanted_lines = Counter([12, 13, 14, 15, 19])
        require(
            "positive markers",
            wanted_lines,
            Counter(line for line, _ in primary_positions(SOURCE)),
        )
        wanted = primary_positions(SOURCE)
        require("pinned positive method positions", wanted, Counter(
            (site.line, site.column) for site in locations(expected).elements()
        ))
        require("edited pinned positive count", 4, locations(changed_expected).total())
        for clippy in (False, True):
            original = check(root, SOURCE, NAMES, expected, clippy=clippy)
            changed = check(root, EDITED, NAMES, changed_expected, clippy=clippy)
            edits(root, (SOURCE, original), (EDITED, changed), clippy=clippy)
    print("five Result boolean queries, typed constants, significant drop, negatives and served reversals matched")


if __name__ == "__main__":
    main()
