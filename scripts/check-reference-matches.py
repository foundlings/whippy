"""Require borrowed Option matches to keep their reference kind in the edit."""
from collections import Counter
import json
import os
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory

from project_edits import scan_groups
from rule_controls import BINARY, Finding, check, driver, edits, package, primary_ranges, require

LINT = "clippy::option_if_let_else"
SOURCE = """#![warn(clippy::option_if_let_else)]
fn read(s: &str) -> usize { s.len() }
fn change(s: &mut str) -> usize { s.make_ascii_uppercase(); s.len() }
fn shared(item: &Option<String>) -> usize {
    match item { Some(v) => read(v), None => 41 }
}
#[deny(clippy::option_if_let_else)]
fn reborrow(item: &mut Option<String>) -> usize {
    let total = match item { Some(v) => change(v), None => 17 };
    item.take();
    total
}
fn guarded(item: &Option<String>) -> usize {
    match item { Some(v) if !v.is_empty() => read(v), _ => 0 }
}
mod custom {
    enum Other { Some(String), None }
    use Other::{Some, None};
    fn read(s: &str) -> usize { s.len() }
    fn inspect(item: &Other) -> usize {
        match item { Some(v) => read(v), None => 0 }
    }
}
#[allow(clippy::option_if_let_else)]
fn suppressed(item: &Option<String>) -> usize {
    match item { Some(v) => read(v), None => 2 }
}
fn main() {}
"""
EDIT = SOURCE.replace("fn shared(item: &Option", "fn shared(item: &mut Option").replace(
    "read(v), None => 41", "change(v), None => 41")
OTHER = """
fn take(v: String) -> usize { v.len() }
fn owned(item: Option<String>) -> usize {
    match item { Some(v) => take(v), None => 12 }
}
fn unrelated(item: &Option<String>, other: &str) -> usize {
    match item { Some(v) => read(other), None => 3 }
}
"""


def compare(folder, root, source, compat):
    spans, fixes = Counter(), Counter()
    expected = driver(folder, source, {LINT}, primary_ranges=spans, suggestions=fixes)
    require("shared and mutable", Counter({5: 1, 9: 1}),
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
    # The owned and captured-argument calls remain driver-only.
    additional = driver(folder, SOURCE + OTHER, {LINT})
    supported = driver(folder, SOURCE, {LINT})
    require("known driver-only sites", Counter({32: 1, 35: 1}),
            Counter(site.line for site, _ in (additional - supported).elements()))
    check(root, SOURCE + OTHER, {LINT}, supported, messages=True)
    isolated = shutil.copy2(BINARY, folder / "whippy")
    result = subprocess.run([isolated, root, "--message-format=json"], capture_output=True,
                            timeout=180, env=dict(os.environ, WHIPPY_CACHE_DIR=""))
    report = json.loads(result.stdout)
    assert any(gap["kind"] == "worker_missing" for gap in report["configuration_gaps"])
    assert not any(row["code"] == LINT for row in report["diagnostics"])
