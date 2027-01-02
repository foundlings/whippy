"""Check overloaded operator chains using original never-returning implementations."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory
import json
import os
import shutil
import subprocess

from nagz_differential import require
from rule_controls import BINARY, check, driver, edits, locations, package, primary_ranges

LINT = "clippy::redundant_else"
SOURCE = """#![allow(dead_code, unused_must_use, unreachable_code)]
#![warn(clippy::redundant_else)]
use std::ops::{Add, Deref, Not};
struct Stop;
impl Deref for Stop {
    type Target = !;
    fn deref(&self) -> &! { loop {} }
}
impl Not for Stop {
    type Output = !;
    fn not(self) -> ! { loop {} }
}
impl Add for Stop {
    type Output = !;
    fn add(self, _: Self) -> ! { loop {} }
}
struct Go;
impl Add for Go { type Output = (); fn add(self, _: Self) {} }
impl Go { fn work(&self) {} }
fn tail(k: u8) {
    if k == 1 { *Stop } else if k == 2 { !Stop } else if k == 3 { Stop + Stop }
    else if k == 4 { Stop.not() } else if k == 5 { Stop::add(Stop, Stop) } else { () };
}
fn statements(k: u8) {
    if k == 1 { *Stop; } else if k == 2 { !Stop; } else if k == 3 { Stop + Stop; }
    else if k == 4 { Stop.not(); } else if k == 5 { Stop::add(Stop, Stop); } else { () };
}
fn reachable(k: u8) {
    if k == 1 { !Stop; } else if k == 2 { Go + Go; } else { () };
    if k == 1 { Go.work(); } else { () };
    if k == 1 { let _f = || { !Stop; }; } else { () };
    if k == 1 { !Stop; } else if k == 2 { () } else { () };
}
#[allow(clippy::redundant_else)]
fn suppressed(a: bool) { if a { !Stop; } else { () }; }
fn main() {}
"""
EDIT = SOURCE.replace("type Output = !;\n    fn add(self, _: Self) -> ! { loop {} }",
                      "type Output = ();\n    fn add(self, _: Self) {}")

with TemporaryDirectory(prefix="whippy-branch-") as tmp:
    folder = Path(tmp)
    root = package(folder)
    ranges, fixes = Counter(), Counter()
    initial = driver(folder, SOURCE, {LINT}, primary_ranges=ranges, suggestions=fixes)
    require("chain ends", Counter({22: 1, 26: 1}),
            Counter(site.line for site in locations(initial).elements()))
    changed = driver(folder, EDIT, {LINT})
    require("reachable operator", Counter(), locations(changed))
    for compat in (False, True):
        first = check(root, SOURCE, {LINT}, initial, clippy=compat, messages=True)
        require("primary extents", ranges, primary_ranges(first, {LINT}))
        second = check(root, EDIT, {LINT}, changed, clippy=compat)
        edits(root, (SOURCE, first), (EDIT, second), clippy=compat)
        print("Suggestion groups", fixes.total(), "Whippy", sum(
            len(row.get("suggestions", [])) for row in first["diagnostics"] if row["code"] == LINT))
    (root / "main.rs").write_text(SOURCE)
    isolated = shutil.copy2(BINARY, folder / "whippy")
    result = subprocess.run([isolated, root, "--message-format=json"], capture_output=True,
                            timeout=180, env=dict(os.environ, WHIPPY_CACHE_DIR=""))
    report = json.loads(result.stdout)
    assert any(g["kind"] == "worker_missing" for g in report["configuration_gaps"])
    assert not any(row["code"] == LINT for row in report["diagnostics"])
