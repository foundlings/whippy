"""Compare single-binding matches in array lengths with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::match_single_binding"
NAMES = {LINT, "unfulfilled_lint_expectations"}
SOURCE = """#![warn(clippy::match_single_binding)]
#![allow(dead_code)]
struct Direct { value: [u8; match 4 { n => n + 1 }] }
struct Block { value: [u8; { match 4 { n => n + 1 } }] }
struct Guarded { value: [u8; match 4 { n if n > 0 => n + 1, _ => 1 }] }
struct Multiple { value: [u8; match 4 { 0 => 1, n => n + 1 }] }
const FOUR: usize = 4;
struct Constant { value: [u8; match 4 { FOUR => 5 }] }
struct Unit;
struct UnitPattern { value: [u8; match 4 { Unit => 5 }] }
fn main() {}
"""
EDITED = SOURCE.replace("match 4 { n => n + 1 }", "4 + 1", 2)


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        driver_folder = folder / "driver"
        driver_folder.mkdir()
        root = package(folder)
        original_driver = driver(driver_folder, SOURCE, NAMES)
        expected = Counter({
            Finding(LINT, "main.rs", 3, 29, "warning"): 1,
            Finding(LINT, "main.rs", 4, 31, "warning"): 1,
        })
        require("pinned positive and exclusion sites", expected, locations(original_driver))
        edited_driver = driver(driver_folder, EDITED, NAMES)
        require("pinned edited exclusions", Counter(), locations(edited_driver))
        for clippy in (False, True):
            original = check(root, SOURCE, NAMES, original_driver, messages=True, clippy=clippy)
            changed = check(root, EDITED, NAMES, edited_driver, messages=True, clippy=clippy)
            edits(root, (SOURCE, original), (EDITED, changed), (SOURCE, original), clippy=clippy)
    print("array-length single-binding diagnostics, edits and reversal match Clippy")


if __name__ == "__main__":
    main()
