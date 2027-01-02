"""Delay string lengths with the closure arity of the standard receiver."""
from collections import Counter
import json
import os
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory

from project_edits import scan_groups
from rule_controls import BINARY, Finding, check, driver, edits, package, primary_ranges, require

LINT = "clippy::or_fun_call"
SOURCE = """#![warn(clippy::or_fun_call)]
fn ident(n: i32) -> i32 { n }
fn first(arg: Option<i32>) -> i32 {
    arg.map_or("hello".to_string().len() as i32, ident)
}
#[deny(clippy::or_fun_call)]
fn second(arg: Result<i32, ()>) -> i32 {
    arg.map_or("abc".to_string().len() as i32, ident)
}
fn delayed(arg: Option<i32>) -> i32 {
    arg.map_or_else(|| "hello".to_string().len() as i32, ident)
}
struct Custom;
impl Custom {
    fn map_or(self, value: i32, _: fn(i32) -> i32) -> i32 { value }
}
fn other() -> i32 { Custom.map_or("hello".to_string().len() as i32, ident) }
#[allow(clippy::or_fun_call)]
fn quiet(arg: Option<i32>) -> i32 {
    arg.map_or("hello".to_string().len() as i32, ident)
}
fn main() {}
"""
EDIT = SOURCE.replace("first(arg: Option<i32>", "first(arg: Result<i32, ()>")


def compare(folder, root, source, compat):
    spans, fixes = Counter(), Counter()
    expected = driver(folder, source, {LINT}, primary_ranges=spans, suggestions=fixes)
    require("Option and Result", Counter({4: 1, 8: 1}),
            Counter(site.line for site, _ in expected.elements()))
    require("one fix per site", 2, fixes.total())
    report = check(root, source, {LINT}, expected, clippy=compat, messages=True)
    require("primary spans", spans, primary_ranges(report, {LINT}))
    actual = Counter(
        (Finding(LINT, row["path"], row["line"], row["column"], row["severity"]), group)
        for row in report["diagnostics"] if row["code"] == LINT
        for group in scan_groups(row, lambda path: path)
    )
    require("edits and applicability", fixes, actual)
    return report


with TemporaryDirectory(dir="scratch") as temporary:
    folder = Path(temporary).resolve()
    root = package(folder)
    for compat in (False, True):
        original = compare(folder, root, SOURCE, compat)
        changed = compare(folder, root, EDIT, compat)
        edits(root, (SOURCE, original), (EDIT, changed), clippy=compat)
    isolated = shutil.copy2(BINARY, folder / "whippy")
    result = subprocess.run([isolated, root, "--message-format=json"], capture_output=True,
                            timeout=180, env=dict(os.environ, WHIPPY_CACHE_DIR=""))
    report = json.loads(result.stdout)
    assert any(gap["kind"] == "worker_missing" for gap in report["configuration_gaps"])
    assert not any(row["code"] == LINT for row in report["diagnostics"])
