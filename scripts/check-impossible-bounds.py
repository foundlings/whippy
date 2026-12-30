"""Compare contradictory bounds across ordered types."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from project_edits import scan_groups
from rule_controls import BINARY, Finding, check, driver, locations, package, require

LINT = "clippy::impossible_comparisons"
SOURCE = """#![warn(clippy::impossible_comparisons)]
use std::cmp::Ordering;
struct Rank(u16);
impl PartialEq<u16> for Rank {
    fn eq(&self, n: &u16) -> bool { self.0 == *n }
}
impl PartialOrd<u16> for Rank {
    fn partial_cmp(&self, n: &u16) -> Option<Ordering> { self.0.partial_cmp(n) }
}
impl PartialEq<Rank> for u16 {
    fn eq(&self, n: &Rank) -> bool { *self == n.0 }
}
impl PartialOrd<Rank> for u16 {
    fn partial_cmp(&self, n: &Rank) -> Option<Ordering> { self.partial_cmp(&n.0) }
}
const LOW: u16 = 7;
const HIGH: u16 = 12;
fn inspect(r: Rank, other: Rank, name: &str, pair: [u8;2], ch: char, f: f32, next: fn()->u16) {
    let _ = r < LOW && r > HIGH; // hit
    let _ = 9 >= r && 14 < r; // hit
    let _ = r < LOW && r > LOW; // hit
    let _ = r <= u16::MIN + 1 && r > HIGH; // hit
    let _ = r < { 4 } && r > { 5 }; // hit
    let _ = name < "apple" && name > "plum"; // hit
    let _ = pair < [1, 3] && pair > [1, 5]; // hit
    let _ = ch <= 'c' && ch > 'g'; // hit
    let _ = f < std::f32::consts::E && f > std::f32::consts::PI; // hit
    let _ = r > LOW && r < HIGH;
    let _ = name > "apple" && name < "plum";
    let _ = pair > [1, 3] && pair < [1, 5];
    let _ = ch >= 'c' && ch < 'g';
    let _ = f > std::f32::consts::E && f < std::f32::consts::PI;
    let _ = r <= LOW && r >= LOW;
    let _ = r < LOW && other > HIGH;
    let _ = next() < LOW && next() > HIGH;
    const E: u16 = 3;
    const PI: u16 = 11;
    let _ = r < E && r > PI; // hit
    let _ = f < std::f32::consts::LN_2 && f > std::f32::consts::SQRT_2; // hit
    let _ = f < 0.0 || f > 1.0; // NaN
}
fn main() {}
"""
EDITED = SOURCE.replace("r < LOW && r > HIGH; // hit", "r < 20 && r > HIGH;")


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
    nan_line = next(i for i, line in enumerate(text.splitlines(), 1) if line.endswith("// NaN"))
    require("float disjunction", Counter(), Counter(d["line"] for d in report["diagnostics"]
                                     if d["code"] == "clippy::manual_range_contains"
                                     and d["line"] == nan_line))
    actual = Counter((Finding(LINT, d["path"], d["line"], d["column"], d["severity"]), group)
                     for d in report["diagnostics"] if d["code"] == LINT
                     for group in scan_groups(d, lambda name: name))
    require("unexpected comparison edits", fixes, actual)
    return text, report


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        initial = reference(folder, SOURCE, 11)
        changed = reference(folder, EDITED, 10)
        root = package(folder)
        for clippy in (False, True):
            first = verify(root, SOURCE, initial, clippy)
            second = verify(root, EDITED, changed, clippy)
            compare_served(BINARY, root, folder / f"cache-{clippy}", root / "main.rs",
                           [first, second, first], clippy=clippy)


if __name__ == "__main__":
    main()
