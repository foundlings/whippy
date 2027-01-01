"""Compare written angle conversions with pinned Clippy and served edits."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, package, primary_ranges, require
from project_edits import scan_groups

LINT = "clippy::suboptimal_flops"
SOURCE = """#![warn(clippy::suboptimal_flops)]
#![allow(dead_code)]
fn angles(x: f32, y: f64, n: i32) {
    let _ = x * 180.0 / std::f32::consts::PI; // expect degrees
    let _ = n as f64 * std::f64::consts::PI / 180.0; // expect radians
    let _ = 90. * std::f64::consts::PI / 180.; // expect radians
    let _ = x * 90.0 / std::f32::consts::PI;
    let _ = x * std::f32::consts::PI / 90.0;
    let _ = x * 180.0 / std::f32::consts::E;
    let _ = x * 80.0 * std::f32::consts::PI / 180.0;
    let _ = y * 180.0 / std::f64::consts::PI; // expect degrees
}
fn main() {}
"""


def compare(folder, root, source, expected_lines):
    ranges, suggestions = Counter(), Counter()
    expected = driver(folder, source, {LINT}, primary_ranges=ranges, suggestions=suggestions)
    require("pinned control lines", Counter(expected_lines),
            Counter(site.line for site, _ in expected.elements()))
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
        original = compare(folder, root, SOURCE, (4, 5, 6, 11))
        fixed = SOURCE.replace("x * 180.0 / std::f32::consts::PI", "x.to_degrees()", 1)
        fixed = fixed.replace("n as f64 * std::f64::consts::PI / 180.0", "(n as f64).to_radians()")
        fixed = fixed.replace("90. * std::f64::consts::PI / 180.", "90.0_f64.to_radians()")
        fixed = fixed.replace("y * 180.0 / std::f64::consts::PI", "y.to_degrees()")
        clean = compare(folder, root, fixed, ())
        edits(root, (SOURCE, original), (fixed, clean), clippy=True)
    print("Pinned angle diagnostics, edits and served reversals matched.")


if __name__ == "__main__":
    main()
