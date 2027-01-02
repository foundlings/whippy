"""Compare direct immutable locals with rustc and Clippy, including live edits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from project_edits import scan_groups
from rule_controls import check, driver, edits, locations, package, primary_ranges

NAME = "unused_variables"
SOURCE = """#![allow(dead_code)]
fn direct() { let local = 11; }
#[warn(unused_variables)]
fn warning() { let next = 2u32; }
#[deny(unused_variables)]
fn denied() { let count = 90; }
#[allow(unused_variables)]
fn allowed() { let quiet = 6; }
fn read() -> i32 { let local = 7; local }
fn skip() { let _quiet = 0; }
fn capture() { let item = 42; let _f = || item; }
fn main() {}
"""
EDITED = SOURCE.replace("11;", "11; let _ = local;").replace(
    "2u32;", "2u32; let _ = next;").replace("90;", "90; let _ = count;")
EXPECTED = Counter(Finding(NAME, "main.rs", line, col, level) for line, col, level in [
    (2, 19, "warning"), (4, 20, "warning"), (6, 19, "error")])

with TemporaryDirectory(prefix="whippy-unused-local-") as tmp:
    folder = Path(tmp)
    root = package(folder)
    for compiler in ("rustc", "clippy-driver"):
        spans, fixes = Counter(), Counter()
        original = driver(folder, SOURCE, {NAME}, compiler=compiler,
                          primary_ranges=spans, suggestions=fixes)
        used = driver(folder, EDITED, {NAME}, compiler=compiler)
        require("direct binding sites", EXPECTED, locations(original))
        require("inserted reads", Counter(), locations(used))
        compat = compiler == "clippy-driver"
        first = check(root, SOURCE, {NAME}, original, messages=True, clippy=compat)
        require("binding spans", spans, primary_ranges(first, {NAME}))
        observed = Counter(
            (Finding(NAME, row["path"], row["line"], row["column"], row["severity"]), group)
            for row in first["diagnostics"] if row["code"] == NAME
            for group in scan_groups(row, lambda path: path))
        require("machine-applicable underscore edits", fixes, observed)
        second = check(root, EDITED, {NAME}, used, messages=True, clippy=compat)
        edits(root, (SOURCE, first), (EDITED, second), clippy=compat)
        print(compiler, "suggestion groups", fixes.total(), "Whippy", sum(
            len(row.get("suggestions", [])) for row in first["diagnostics"] if row["code"] == NAME))
