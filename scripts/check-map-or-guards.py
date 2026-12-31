"""Compare boolean map_or predicates, comparison precedence and version guards."""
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

LINT = "clippy::unnecessary_map_or"
PATH = "ui/unnecessary_map_or.rs"
SOURCE = """#![warn(clippy::unnecessary_map_or)]
#![allow(dead_code, unused)]
struct Local;
impl Local { fn map_or(self, _: bool, _: fn(i32) -> bool) -> bool { true } }
struct NoEq;
struct Droppy;
impl Drop for Droppy { fn drop(&mut self) {} }
fn positive(n: i32) -> bool { n > 0 }
fn sample(o: Option<i32>, r: Result<i32, NoEq>, b: &Option<i32>, cap: i32) {
    let _ = o.map_or(false, positive); // hit
    let _ = o.map_or(true, positive); // hit
    let _ = o.map_or(false, |v| v > cap); // hit
    let _ = b.map_or(true, |v| v > 2); // hit
    let _ = r.map_or(false, |v| v == 1); // hit
    let _ = !o.map_or(false, |v| { v == 1 }); // hit
    let _ = o.map_or(true, |v| 2 != v).then_some(1); // hit
    assert!(Some("a").map_or(false, |v| v == "a")); // hit
    assert!(o.map_or(false, |v| v == 2).then_some(1).is_some()); // hit
    assert!(o.map_or(false, |v| v == 2), "bad",); // hit
    debug_assert!(o.map_or(false, |v| v == 2), "bad",); // hit
    assert!(o.map_or(false, |v| v == 2),); // hit
    debug_assert!(o.map_or(false, |v| v == 2),); // hit
    assert!(true, "map_or");
    let _ = Some(Droppy).map_or(false, |v| { drop(v); true }); // hit
    let _ = Local.map_or(false, positive);
    let _ = Ok::<i32, NoEq>(5).map_or(true, positive);
}
#[clippy::msrv = "1.69.0"]
fn old(o: Option<i32>) { let _ = o.map_or(false, positive); }
#[clippy::msrv = "1.81.0"]
fn older(o: Option<i32>) { let _ = o.map_or(true, positive); }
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
    require("driver suggestions", locations(expected), Counter(s for s, g in fixes.elements()
            if len(g) in (1, 2) and all(e[-1] == "MachineApplicable" for e in g)))
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
    require("map_or edits", fixes, groups(report, "main.rs"))
    return source, report


def pinned(report, level):
    fixture = CACHE / PATH
    stderr = fixture.with_suffix(".stderr").read_text()
    expected = Counter((int(line), int(col), msg, level) for msg, line, col in re.findall(
        r"^error: (this `map_or` can be simplified)\n +--> tests/ui/unnecessary_map_or.rs:(\d+):(\d+)", stderr, re.M))
    actual = Counter((r["line"], r["column"], r["message"], r["severity"])
                     for r in report["diagnostics"] if r["code"] == LINT and r["path"] == PATH)
    if expected.total() != 30:
        raise ValueError(expected)
    require("pinned map_or sites", expected, actual)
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
        raise ValueError("applied map_or edits differ from pinned fixed source")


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
        changed = SOURCE.replace("o.map_or(false, positive); // hit", "o.is_some_and(positive);")
        changed = changed.replace('v == 2), "bad",', 'v == 2), "changed",')
        edits(root, verify(folder, root, SOURCE), verify(folder, root, changed), clippy=True)
