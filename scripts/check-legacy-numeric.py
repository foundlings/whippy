"""Compare legacy numeric constants, method identities and replacement ranges."""
from collections import Counter
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

from clippy_tree import CACHE
from nagz_differential import Finding, parse_whippy
from project_edits import scan_groups
from rule_controls import BINARY, check, driver, edits, locations, package, require

LINT = "clippy::legacy_numeric_constants"
PATH = "ui/legacy_numeric_constants.rs"
PATHS = (PATH,)
SOURCE = """#![warn(clippy::legacy_numeric_constants)]
#![allow(unused, deprecated)]
use core::u32::MAX as LIMIT; // hit
type Word = i16;
struct Local;
impl Local { fn max_value() -> i32 { 0 } }
mod shadow {
    pub mod std { pub mod u32 { pub const MAX: u32 = 8; } }
    pub fn value() -> u32 { std::u32::MAX }
}
macro_rules! sample_bound {
    () => { std::u16::MIN }; // hit
}
macro_rules! unused_bound {
    () => { std::u64::MAX };
}
fn sample() {
    let _ = sample_bound!();
    let _ = LIMIT; // hit
    let _ = ::std::u16::MIN; // hit
    let _ = core::f32::EPSILON; // hit
    let _ = (<Word>::max_value()); // hit
    let _ = ((i32::min_value)()); // hit
    assert_eq!(1, (u8::max_value())); // hit
    let _ = Local::max_value();
    let _ = u32::MAX;
    let _ = std::primitive::u32::MAX;
    let _ = std::f32::consts::PI;
}
#[clippy::msrv = "1.42.0"]
fn old() { let _ = std::u8::MIN; }
#[clippy::msrv = "1.43.0"]
fn new() { let _ = i32::min_value(); } // hit
fn main() {}
"""


def groups(report, path):
    return Counter((Finding(LINT, path, row["line"], row["column"], row["severity"]), group)
                   for row in report["diagnostics"] if row["code"] == LINT and row["path"] == path
                   for group in scan_groups(row, lambda name: name))


def verify(folder, root, source):
    fixes = Counter()
    expected = driver(folder, source, {LINT}, suggestions=fixes)
    marked = Counter(i for i, line in enumerate(source.splitlines(), 1) if line.endswith("// hit"))
    require("driver sites", marked, Counter(s.line for s in locations(expected).elements()))
    require("driver suggestions", Counter(s for (s, m) in expected.elements() if m.startswith("usage")), Counter(s for s, g in fixes.elements()
            if len(g) == 1 and all(e[-1] == "MachineApplicable" for e in g)))
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
    require("numeric edits", fixes, groups(report, "main.rs"))
    return source, report


def pinned(report, level):
    fixture = CACHE / PATH
    stderr = fixture.with_suffix(".stderr").read_text()
    expected = Counter((int(line), int(col), msg, level) for msg, line, col in re.findall(
        r"^error: (usage of a legacy numeric (?:constant|method))\n +--> tests/ui/legacy_numeric_constants.rs:(\d+):(\d+)", stderr, re.M))
    actual = Counter((r["line"], r["column"], r["message"], r["severity"])
                     for r in report["diagnostics"] if r["code"] == LINT and r["path"] == PATH)
    if expected.total() != 23:
        raise ValueError(expected)
    require("pinned numeric sites", expected, actual)
    fixes = groups(report, PATH)
    require("one group per primary", Counter((line, col) for line, col, _, _ in expected.elements()),
            Counter((site.line, site.column) for site, _ in fixes.elements()))
    lines = fixture.read_text().splitlines(keepends=True)
    offsets = [0]
    for line in lines:
        offsets.append(offsets[-1] + len(line))
    text = "".join(lines)
    boundary = len(text)
    for path, (line, col), (end_line, end_col), replacement, app in sorted(
            (edit for _, group in fixes.elements() for edit in group), reverse=True):
        start = offsets[line - 1] + col - 1
        end = offsets[end_line - 1] + end_col - 1
        if path != PATH or app != "MachineApplicable" or not 0 <= start <= end <= boundary:
            raise ValueError((path, start, end, app))
        text = text[:start] + replacement + text[end:]
        boundary = start
    if text != fixture.with_suffix(".fixed").read_text():
        raise ValueError("applied numeric edits differ from pinned fixed source")


def profiles():
    from replay_binaries import require_worker
    from ui_scan import prepare
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        root = Path(temp).resolve()
        prepare(CACHE, root, [PATH])
        for flags in ([], ["--compat=clippy"], ["--compat=clippy", "-Dwarnings"]):
            process = subprocess.run([BINARY, root, *flags, "--message-format=json"],
                capture_output=True, timeout=180, env=dict(os.environ, WHIPPY_CACHE_DIR="",
                CARGO_NET_OFFLINE="true", CARGO_TARGET_DIR=str(root / "metadata")))
            report = json.loads(process.stdout)
            require_worker(report)
            parse_whippy(process.returncode, process.stdout, profile="--compat=clippy" in flags)
            pinned(report, "error" if "-Dwarnings" in flags else "warning")


if __name__ == "__main__":
    if sys.argv[1:] == ["--pinned"]:
        profiles()
        sys.exit(0)
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        folder = Path(temp).resolve()
        root = package(folder)
        changed = SOURCE.replace("core::u32::MAX as LIMIT; // hit", "local::MAX as LIMIT;").replace(
            "type Word", "mod local { pub const MAX: u32 = 3; }\ntype Word").replace(
            "let _ = LIMIT; // hit", "let _ = LIMIT;")
        edits(root, verify(folder, root, SOURCE), verify(folder, root, changed), clippy=True)
