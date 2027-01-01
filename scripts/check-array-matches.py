"""Compare single-binding matches in array lengths with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from project_edits import scan_groups
from rule_controls import check, driver, edits, locations, package, primary_ranges

LINT = "clippy::match_single_binding"
NAMES = {LINT, "unfulfilled_lint_expectations"}
SOURCE = """#![warn(clippy::match_single_binding)]
#![allow(dead_code)]
struct Direct { value: [u8; match 4 { n => n + 1 }] }
struct Block { value: [u8; { match 4 { n => n + 1 } }] }
struct Guarded { value: [u8; match 4 { n if n > 0 => n + 1, _ => 1 }] }
struct Multiple { value: [u8; match 4 { 0 => 1, n => n + 1 }] }
#[derive(PartialEq, Eq)]
struct Unit;
#[allow(non_upper_case_globals)]
const entry: Unit = Unit;
struct Constant { value: [u8; match Unit { entry => 5 }] }
struct UnitPattern { value: [u8; match Unit { Unit => 5 }] }
fn main() {}
"""
EDITED = SOURCE.replace("match 4 { n => n + 1 }", "4 + 1", 2)


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        driver_folder = folder / "driver"
        driver_folder.mkdir()
        root = package(folder)
        ranges, suggestions = Counter(), Counter()
        original_driver = driver(driver_folder, SOURCE, NAMES, primary_ranges=ranges, suggestions=suggestions)
        require("two driver suggestions", 2, suggestions.total())
        expected = Counter({
            Finding(LINT, "main.rs", 3, 29, "warning"): 1,
            Finding(LINT, "main.rs", 4, 30, "warning"): 1,
        })
        require("pinned positive and exclusion sites", expected, locations(original_driver))
        edited_driver = driver(driver_folder, EDITED, NAMES)
        require("pinned edited exclusions", Counter(), locations(edited_driver))
        for clippy in (False, True):
            original = check(root, SOURCE, NAMES, original_driver, messages=True, clippy=clippy)
            require("array primary ranges", ranges, primary_ranges(original, NAMES))
            actual = Counter(
                (Finding(LINT, row["path"], row["line"], row["column"], row["severity"]), group)
                for row in original["diagnostics"] if row["code"] == LINT
                for group in scan_groups(row, lambda path: path)
            )
            require("array replacements and applicability", suggestions, actual)
            changed = check(root, EDITED, NAMES, edited_driver, messages=True, clippy=clippy)
            edits(root, (SOURCE, original), (EDITED, changed), (SOURCE, original), clippy=clippy)
    print("array-length single-binding diagnostics, edits and reversal match Clippy")


if __name__ == "__main__":
    main()
