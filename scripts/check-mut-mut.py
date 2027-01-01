"""Compare written mutable-reference chains with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from project_edits import scan_groups
from rule_controls import Finding, check, driver, edits, locations, package, primary_ranges, require

LINT = "clippy::mut_mut"
SOURCE = """#![warn(clippy::mut_mut)]
#![allow(dead_code)]
fn function(value: &mut &mut u32) {}
fn main() {
    let value = &mut &mut 1u32;
    let typed: &mut &mut u32 = &mut &mut 2;
    let triple: &mut &mut &mut u32 = &mut &mut &mut 3;
    let raw: *mut *mut u32 = std::ptr::null_mut();
    let shared: &mut &u32 = &mut &3;
    let shared_outer: & &mut u32 = & &mut 4;
    let mut number = 0;
    let _ = &mut &raw mut number;
    let _ = (raw, shared, shared_outer);
}
#[allow(clippy::mut_mut)]
fn allowed(value: &mut &mut u32) {}
"""
EDITED = SOURCE.replace("let value = &mut &mut 1u32;", "let value = &mut 1u32;")
REBORROW = """#![warn(clippy::mut_mut)]
fn reborrow(mut value: &mut u32) { let _again = &mut value; }
fn main() {}
"""


def oracle(folder, source, expected_count):
    suggestions = Counter()
    ranges = Counter()
    expected = driver(folder, source, {LINT}, suggestions=suggestions, primary_ranges=ranges)
    require("primary sites", expected_count, locations(expected).total())
    require("MaybeIncorrect suggestions", expected_count,
            sum(count for (_, group), count in suggestions.items()
                if group and group[0][-1] == "MaybeIncorrect"))
    return expected, suggestions, ranges


def verify(root, source, expected, suggestions, ranges, clippy):
    report = check(root, source, {LINT}, expected, clippy=clippy)
    require("primary spans", ranges, primary_ranges(report, {LINT}))
    actual = Counter(
        (Finding(row["code"], row["path"], row["line"], row["column"], row["severity"]), group)
        for row in report["diagnostics"] if row["code"] == LINT
        for group in scan_groups(row, lambda name: name)
    )
    require("exact MaybeIncorrect prefix edits", suggestions, actual)
    return source, report


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        original = oracle(folder, SOURCE, 6)
        changed = oracle(folder, EDITED, 5)
        require("edited primary sites", 5, locations(changed[0]).total())
        inferred = driver(folder, REBORROW, {LINT})
        require("pinned inferred reborrow diagnostic", 1, locations(inferred).total())
        root = package(folder)
        for clippy in (False, True):
            first = verify(root, SOURCE, *original, clippy)
            second = verify(root, EDITED, *changed, clippy)
            edits(root, first, second, first, clippy=clippy)
            check(root, REBORROW, {LINT}, Counter(), clippy=clippy)
            for level in ("deny", "allow"):
                revised = SOURCE.replace("#![warn(", f"#![{level}(", 1)
                expected = driver(folder, revised, {LINT})
                require(f"pinned {level} count", 6 if level == "deny" else 0,
                        locations(expected).total())
                check(root, revised, {LINT}, expected, clippy=clippy)
    print("Written mutable-reference chains, MaybeIncorrect edits and served reversal matched.")


if __name__ == "__main__":
    main()
