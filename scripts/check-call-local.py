"""Unused direct call results keep the call and get only a binding edit."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from project_edits import scan_groups
from rule_controls import check, driver, edits, package, primary_ranges

NAME = "unused_variables"
SOURCE = """#![allow(dead_code)]
fn choose(x: u8) -> u8 { x }
fn direct() { let n = 42; let value = choose(2); }
#[deny(unused_variables)]
fn denied() { let extra = choose(9); }
fn used() -> u8 { let kept = choose(4); kept }
fn skip() { let _ignored = choose(8); }
#[allow(unused_variables)]
fn allowed() { let quiet = choose(5); }
struct Other;
impl Other { fn choose(&self, x: u8) -> u8 { x } }
fn main() {}
"""
EDIT = SOURCE.replace("choose(2);", "choose(2); let _ = value;").replace(
    "choose(9);", "choose(9); let _ = extra;")
METHOD = "fn method() { let separate = Other.choose(2); }\n"


def compare(folder, root, source, lines, compiler):
    spans, fixes = Counter(), Counter()
    expected = driver(folder, source, {NAME}, compiler=compiler,
                      primary_ranges=spans, suggestions=fixes)
    require("driver sites", Counter(lines), Counter(site.line for site, _ in expected.elements()))
    report = check(root, source, {NAME}, expected, messages=True, clippy=compiler == "clippy-driver")
    require("name ranges", spans, primary_ranges(report, {NAME}))
    actual = Counter(
        (Finding(NAME, row["path"], row["line"], row["column"], row["severity"]), group)
        for row in report["diagnostics"] if row["code"] == NAME
        for group in scan_groups(row, lambda path: path))
    require("underscore edits", fixes, actual)
    require("one edit per binding", len(lines), fixes.total())
    return report, expected


with TemporaryDirectory(dir="scratch") as tmp:
    folder = Path(tmp).resolve()
    root = package(folder)
    for compiler in ("rustc", "clippy-driver"):
        first, supported = compare(folder, root, SOURCE, [3, 3, 5], compiler)
        changed, _ = compare(folder, root, EDIT, [3], compiler)
        compat = compiler == "clippy-driver"
        edits(root, (SOURCE, first), (EDIT, changed), clippy=compat)
        more = driver(folder, SOURCE + METHOD, {NAME}, compiler=compiler)
        require("method remains driver-only", Counter([13]),
                Counter(site.line for site, _ in (more - supported).elements()))
        check(root, SOURCE + METHOD, {NAME}, supported, messages=True, clippy=compat)
