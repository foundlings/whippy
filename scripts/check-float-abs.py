"""Compare written angle conversions with pinned Clippy and served edits."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, package, primary_ranges, require
from project_edits import scan_groups

LINT = "clippy::suboptimal_flops"
SOURCE = """#![warn(clippy::suboptimal_flops)]
#![allow(dead_code)]
struct Pair { x: f64, y: f64 }
fn controls(value: f64, pair: Pair) {
    let _ = if value >= 0.0 { value } else { -value }; // expect abs
    let _ = if 0.0 < pair.x { pair.x } else { -pair.x }; // expect abs
    let _ = if value < 0.0 { value } else { -value }; // expect neg_abs
    let _ = if pair.x > 0.0 { pair.x } else { -pair.y };
    let _ = if value > 0.0 { value + 1.0 } else { -(value + 1.0) };
}
fn negative(x: i32, f: f64) {

    let _ = if f > 1.0 { f } else { -f };
    let _ = if f > 0.0 { let _ = f; f } else { -f };
}
#[clippy::msrv = "1.84.0"]
const fn old(x:f32) -> f32 { if x < 0.0 { -x } else { x } }
#[clippy::msrv = "1.85.0"]
const fn new(x:f32) -> f32 { if x < 0.0 { -x } else { x } } // expect abs
fn main() {}
"""


def compare(folder, root, source, expected_lines):
    ranges, suggestions = Counter(), Counter()
    expected = driver(folder, source, {LINT}, primary_ranges=ranges, suggestions=suggestions)
    require("pinned control lines", Counter(expected_lines),
            Counter(site.line for site, _ in expected.elements()))
    require("one edit per site", len(expected_lines), suggestions.total())
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
    require("primary spans", ranges, primary_ranges(report, {LINT}))
    actual = Counter(
        (Finding(LINT, row["path"], row["line"], row["column"], row["severity"]), group)
        for row in report["diagnostics"] if row["code"] == LINT
        for group in scan_groups(row, lambda path: path)
    )
    require("replacement and applicability", suggestions, actual)
    return report


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        expected_lines = [i for i, line in enumerate(SOURCE.splitlines(), 1) if "// expect " in line]
        # Clippy also reports this outside the supported primitive float subset.
        outside = """#![warn(clippy::suboptimal_flops)]
fn excluded(x:i32) {
    let _ = if x > 0 { x } else { -x };
}
fn main() {}
"""
        require("upstream outside scope", 1, driver(folder, outside, {LINT}).total())
        check(root, outside, {LINT}, Counter(), clippy=True)
        original = compare(folder, root, SOURCE, expected_lines)
        fixes = Counter()
        driver(folder, SOURCE, {LINT}, suggestions=fixes)
        lines = SOURCE.splitlines(keepends=True)
        for _, ((path, start, end, replacement, app),) in sorted(
                fixes.elements(), reverse=True, key=lambda entry: entry[1][0][1]):
            require("local machine edit", ("main.rs", start[0], "MachineApplicable"), (path, end[0], app))
            line = lines[start[0] - 1]
            lines[start[0] - 1] = line[:start[1] - 1] + replacement + line[end[1] - 1:]
        fixed = "".join(lines)
        clean = compare(folder, root, fixed, ())
        edits(root, (SOURCE, original), (fixed, clean), clippy=True)


if __name__ == "__main__":
    main()
