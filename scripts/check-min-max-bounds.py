"""Compare constant min and max combinations."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from project_edits import scan_groups
from rule_controls import BINARY, Finding, check, driver, locations, package, require

LINT = "clippy::min_max"
SOURCE = """#![warn(clippy::min_max)]
use std::cmp::{min, max, min as lower, max as higher};
const HIGH: i32 = 9;
struct Custom;
impl Custom {
    fn min(self, _: i32) -> Self { self }
    fn max(self, _: i32) -> Self { self }
}
fn check(x: i32, s: &str, f: f32) {
    min(2, max(6, x)); // hit
    max(min(x, 2), 6); // hit
    higher(7, lower(3, x)); // hit
    min(x.max(8), 4); // hit
    x.min(2).max(6); // hit
    f.max(5f32).min(2f32); // hit
    f.max(4.0f32).min(1.25f32); // hit
    min("ant", max("wolf", s)); // hit
    s.min("ant").max("wolf"); // hit
    x.min(3).max(3); // hit
    min(6, max(2, x));
    s.min("wolf").max("ant");
    f.max(1.25f32).min(4.0f32);
    Custom.min(2).max(6);
    min(2, max(HIGH, x));
    max(6, min(1, 2));
    x.min(2).min(6);
    {
        fn min(a: i32, _: i32) -> i32 { a }
        fn max(a: i32, _: i32) -> i32 { a }
        min(2, max(6, x));
    }
}
fn main() {}
"""
EDITED = SOURCE.replace("min(2, max(6, x)); // hit", "min(8, max(6, x));")


def reference(folder, text, count):
    fixes = Counter()
    expected = driver(folder, text, {LINT}, suggestions=fixes)
    marked = Counter(i for i, line in enumerate(text.splitlines(), 1) if line.endswith("// hit"))
    require("marked count", count, marked.total())
    require("driver anchors", marked, Counter(s.line for s in locations(expected).elements()))
    require("driver fixes", Counter(), fixes)
    return expected, fixes


def verify(root, text, oracle, clippy):
    expected, fixes = oracle
    report = check(root, text, {LINT}, expected, messages=True, clippy=clippy)
    actual = Counter((Finding(LINT, d["path"], d["line"], d["column"], d["severity"]), group)
                     for d in report["diagnostics"] if d["code"] == LINT
                     for group in scan_groups(d, lambda name: name))
    require("unexpected min/max edits", fixes, actual)
    return text, report


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        initial = reference(folder, SOURCE, 10)
        changed = reference(folder, EDITED, 9)
        root = package(folder)
        for clippy in (False, True):
            first = verify(root, SOURCE, initial, clippy)
            second = verify(root, EDITED, changed, clippy)
            compare_served(BINARY, root, folder / f"cache-{clippy}", root / "main.rs",
                           [first, second, first], clippy=clippy)


if __name__ == "__main__":
    main()
