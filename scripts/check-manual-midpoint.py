"""Compare written manual midpoint controls with pinned Clippy and served edits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from project_edits import scan_groups
from rule_controls import check, driver, edits, package, primary_ranges

LINT = "clippy::manual_midpoint"
NAMES = {LINT}
MESSAGE = "manual implementation of `midpoint` which can overflow"
SOURCE = r'''#![warn(clippy::manual_midpoint)]
macro_rules! two { () => { 2 } }
#[derive(Copy, Clone)] struct Custom;
impl std::ops::Add for Custom {
    type Output = Self;
    fn add(self, _: Self) -> Self { self }
}
impl std::ops::Div<u32> for Custom {
    type Output = Self;
    fn div(self, _: u32) -> Self { self }
}
#[clippy::msrv = "1.84"]
fn older(a: u32) { let _ = (a + 5) / 2; }
#[clippy::msrv = "1.85"]
fn cases(a: u32, f: f32, i: i32) {
    let _ = (a + 5) / 2; // lint
    let _ = (a + 5) >> 1; // lint
    let _ = (f + 5.0) / 2.0; // lint
    let _ = (f + 10.0) * 0.5; // lint
    let _ = 0.5 * (f + 10.0); // lint
    let _: u32 = 5 + (8 + 8) / 2 + 2; // lint
    let _: u32 = const { (8 + 8) / 2 }; // lint
    let _: f64 = const { (8.0f64 + 8.) / 2. }; // lint
    let _: u32 = (u32::default() + u32::default()) / 2; // lint
    let _: u32 = (two!() + two!()) / 2; // lint
    let _ = (a + 1) / 2;
    let _ = (1 + a) / 2;
    let _ = (f + 1.0) / 2.0; // lint
    let _ = (1.0 + f) / 2.0; // lint
    let _ = (a + 5 + 7) / 2;
    let _ = (a + 5) / 4;
    let _ = (a + 5) / two!();
    let _ = (i + 10) / 2;
}
#[clippy::msrv = "1.85"]
fn different_shift_count(value: u16) { let _ = (value + 10) >> 1u32; // lint
}
fn main() {}
fn overloaded(custom: Custom) { let _ = (custom + custom) / 2; }
#[clippy::msrv = "1.86"]
fn old_signed(i: i32) { let _ = (i + 10) / 2; }
#[clippy::msrv = "1.87"]
fn signed(i: i32) { let _ = (i + 10) / 2; // lint
}
'''
REPLACEMENTS = (
    "u32::midpoint(a, 5)",
    "u32::midpoint(a, 5)",
    "f32::midpoint(f, 5.0)",
    "f32::midpoint(f, 10.0)",
    "f32::midpoint(f, 10.0)",
    "u32::midpoint(8, 8)",
    "u32::midpoint(8, 8)",
    "f64::midpoint(8.0f64, 8.)",
    "u32::midpoint(u32::default(), u32::default())",
    "u32::midpoint(two!(), two!())",
    "f32::midpoint(f, 1.0)",
    "f32::midpoint(1.0, f)",
    "u16::midpoint(value, 10)",
    "i32::midpoint(i, 10)",
)
EXPRESSIONS = (
    "(a + 5) / 2",
    "(a + 5) >> 1",
    "(f + 5.0) / 2.0",
    "(f + 10.0) * 0.5",
    "0.5 * (f + 10.0)",
    "(8 + 8) / 2",
    "(8 + 8) / 2",
    "(8.0f64 + 8.) / 2.",
    "(u32::default() + u32::default()) / 2",
    "(two!() + two!()) / 2",
    "(f + 1.0) / 2.0",
    "(1.0 + f) / 2.0",
    "(value + 10) >> 1u32",
    "(i + 10) / 2",
)


def position(source: str, offset: int) -> tuple[int, int]:
    line = source.count("\n", 0, offset) + 1
    column = offset - source.rfind("\n", 0, offset)
    return line, column


def marked(source: str):
    lines = [
        (line_number, line)
        for line_number, line in enumerate(source.splitlines(), 1)
        if "// lint" in line
    ]
    require("pinned midpoint count", len(EXPRESSIONS), len(lines))
    for (line_number, line), expression in zip(lines, EXPRESSIONS, strict=True):
        assignment = line.index("=") + 1
        expression_column = line.index(expression, assignment)
        offset = sum(len(previous) + 1 for previous in source.splitlines()[:line_number - 1]) + expression_column
        yield offset, expression


def expected(source: str) -> Counter:
    findings = Counter()
    for offset, _ in marked(source):
        findings[Finding(LINT, "main.rs", *position(source, offset), "warning"), MESSAGE] += 1
    return findings


def expected_edits(source: str) -> Counter:
    result = Counter()
    marked_cases = list(marked(source))
    require("pinned midpoint count", len(REPLACEMENTS), len(marked_cases))
    for (offset, expression), replacement in zip(marked_cases, REPLACEMENTS, strict=True):
        site = Finding(LINT, "main.rs", *position(source, offset), "warning")
        edit = (
            "main.rs",
            position(source, offset),
            position(source, offset + len(expression)),
            replacement,
            "MachineApplicable",
        )
        result[site, (edit,)] += 1
    return result


def observed_edits(report: dict) -> Counter:
    return Counter(
        (Finding(row["code"], row["path"], row["line"], row["column"], row["severity"]), group)
        for row in report["diagnostics"] if row["code"] == LINT
        for group in scan_groups(row, lambda path: path)
    )


def apply_edits(source: str) -> str:
    changed = source
    for (offset, expression), replacement in reversed(list(zip(marked(source), REPLACEMENTS, strict=True))):
        changed = changed[:offset] + replacement + changed[offset + len(expression):]
    return changed


def main() -> None:
    with TemporaryDirectory(dir="scratch") as temporary:
        directory = Path(temporary).resolve()
        root = package(directory)
        wanted = expected(SOURCE)
        machine_edits = expected_edits(SOURCE)
        pinned_edits = Counter()
        pinned_ranges = Counter()
        pinned = driver(
            directory,
            SOURCE,
            NAMES,
            suggestions=pinned_edits,
            primary_ranges=pinned_ranges,
        )
        require("pinned primary locations, messages and levels", wanted, pinned)
        require("pinned exact machine edits", machine_edits, pinned_edits)
        changed = apply_edits(SOURCE)
        for compatibility in (False, True):
            before = check(root, SOURCE, NAMES, wanted, messages=True, clippy=compatibility)
            require("Whippy exact primary spans", pinned_ranges, primary_ranges(before, NAMES))
            require("Whippy exact machine edits", machine_edits, observed_edits(before))
            after = check(root, changed, NAMES, Counter(), messages=True, clippy=compatibility)
            edits(root, (SOURCE, before), (changed, after), clippy=compatibility)
    print("manual midpoint pinned diagnostics, exact edits and served reversal matched")


if __name__ == "__main__":
    main()
