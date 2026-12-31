"""Compare shared Vec reads and unused mutable references with Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from edit_observations import compare_served
from nagz_differential import Finding, require
from rule_controls import BINARY, check, driver, locations, package

LINT = "clippy::needless_pass_by_ref_mut"
SOURCE = Path("corpus/typed/needless_pass_by_ref_mut.rs").read_text()
EDITED = SOURCE.replace("values.len()", "{ values.clear(); values.len() }", 1).replace(
    " // hit\n", " // clean\n", 1)


WRITTEN = SOURCE.replace(
    "fn unused_scalar(value: &mut i32) {} // hit",
    "fn unused_scalar(value: &mut i32) { *value = 1; } // clean", 1)


def expected(text):
    rows = Counter()
    lines = text.splitlines()
    for index, line in enumerate(lines, 1):
        level = "error" if "// hit-deny" in line else "warning" if "// hit" in line else None
        if level is not None:
            rows[Finding(LINT, "main.rs", index, line.index("&mut") + 1, level)] += 1
    return rows


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    original_reference = driver(folder, SOURCE, {LINT})
    edited_reference = driver(folder, EDITED, {LINT})
    require("original pinned locations and levels", expected(SOURCE), locations(original_reference))
    require("served mutation locations and levels", expected(EDITED), locations(edited_reference))
    written_reference = driver(folder, WRITTEN, {LINT})
    require("scalar mutation locations and levels", expected(WRITTEN), locations(written_reference))
    require("original, Vec edit and scalar edit counts", [16, 15, 15],
            [expected(text).total() for text in (SOURCE, EDITED, WRITTEN)])
    for clippy in (False, True):
        original = check(root, SOURCE, {LINT}, original_reference, clippy=clippy)
        edited = check(root, EDITED, {LINT}, edited_reference, clippy=clippy)
        written = check(root, WRITTEN, {LINT}, written_reference, clippy=clippy)
        compare_served(BINARY, root, folder / f"cache-{clippy}", root / "main.rs",
                       [(SOURCE, original), (EDITED, edited), (SOURCE, original),
                        (WRITTEN, written), (SOURCE, original)], clippy=clippy)
        unknown = """#![warn(clippy::needless_pass_by_ref_mut)]
fn inspect(values: &mut Vec<i32>) {
    values.unknown_method();
}
fn main() {}
"""
        unresolved = check(root, unknown, {LINT}, Counter(), clippy=clippy)
        if not any(gap["kind"] == "unanswered" for gap in unresolved["configuration_gaps"]):
            raise ValueError(("missing unresolved-use gap", clippy, unresolved["configuration_gaps"]))
        missing = """#![warn(clippy::needless_pass_by_ref_mut)]
fn inspect(values: &mut Missing) {}
fn main() {}
"""
        report = check(root, missing, {LINT}, Counter(), clippy=clippy)
        if not any(gap["kind"] == "unanswered" for gap in report["configuration_gaps"]):
            raise ValueError(("missing unresolved type gap", clippy))
    print("needless_pass_by_ref_mut controls matched and mutation reversed in both profiles")
