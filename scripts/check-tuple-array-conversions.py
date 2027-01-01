"""Compare direct tuple/array projection conversions and served reversals."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, locations, package, primary_ranges, require

LINT = "clippy::tuple_array_conversions"
NAMES = {LINT, "unfulfilled_lint_expectations"}
SOURCE = """#![warn(clippy::tuple_array_conversions)]
fn main() {}
fn check(t: (u8, u8), a: [u8; 2], borrowed: &[u8; 2], vec: Vec<u8>, three: [u8; 3]) {
    let _: [u8; 2] = [t.0, t.1];
    let _: (u8, u8) = (a[0], a[1]);
    let _ = (a[0usize], a[0x1]);
    let _: (u8, u8) = (borrowed[0], borrowed[1]);
    let _: [u8; 2] = [t.1, t.0];
    let _: [u8; 2] = [t.0, t.0];
    let _: (u8, u8) = (vec[0], vec[1]);
    let _: (u8, u8) = (three[0], three[1]);
}
#[clippy::msrv = "1.70"]
fn too_old(input: [u8; 2]) {
    let _ = (input[0], input[1]);
}
"""
REPAIRED = SOURCE.replace("[t.0, t.1]", "t.into()", 1)

with TemporaryDirectory(dir="scratch") as temporary:
    folder = Path(temporary).resolve()
    root = package(folder)
    for level in ("warn", "deny", "allow", "default"):
        if level == "default":
            text = SOURCE.replace("#![warn(clippy::tuple_array_conversions)]", "", 1)
        else:
            text = SOURCE.replace("#![warn(clippy::tuple_array_conversions)]", f"#![{level}(clippy::tuple_array_conversions)]", 1)
        spans, suggestions = Counter(), Counter()
        expected = driver(folder, text, NAMES, primary_ranges=spans, suggestions=suggestions)
        require("no pinned conversion edits", Counter(), suggestions)
        severity = {"warn": "warning", "deny": "error"}.get(level)
        starts = []
        if severity:
            for line_number, line in enumerate(text.splitlines(), 1):
                for expression in ("[t.0, t.1]", "(a[0], a[1])", "(borrowed[0], borrowed[1])", "(a[0usize], a[0x1])"):
                    if expression in line:
                        starts.append((line_number, line.index(expression) + 1))
        require(f"{level} pinned direct conversion locations", Counter(
            Finding(LINT, "main.rs", line, column, severity) for line, column in starts
        ), locations(expected))
        for clippy in (False, True):
            report = check(root, text, NAMES, expected, messages=True, clippy=clippy)
            require("direct conversion ranges", spans, primary_ranges(report, NAMES))
            if any(row.get("suggestions") for row in report["diagnostics"] if row["code"] == LINT):
                raise ValueError("tuple_array_conversions must not provide fixes")
    for clippy in (False, True):
        states = []
        for text in (SOURCE, REPAIRED, SOURCE):
            expected = driver(folder, text, NAMES)
            report = check(root, text, NAMES, expected, messages=True, clippy=clippy)
            states.append((text, report))
        edits(root, *states, clippy=clippy)

print("direct tuple/array conversions, exclusions, levels, no-fix behavior and served reversal matched")
