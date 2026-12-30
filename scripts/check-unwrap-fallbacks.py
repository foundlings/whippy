"""Compare Option and Result fallback diagnostics and edits."""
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

LINT = "clippy::manual_unwrap_or"
PATH = "ui/manual_unwrap_or.rs"
PATHS = (PATH,)
SOURCE = """#![warn(clippy::manual_unwrap_or)]
#![allow(unused, deprecated)]
#![warn(clippy::manual_unwrap_or_default)]
enum Custom { Ok(i32), Err(()) }
fn sample(opt: Option<i32>, result: Result<i32, String>, copy: Result<i32, ()>, other: Custom) {
    let _ = match opt { Some(n) => n, None => 2 + 3 }; // hit
    let _ = if let Some(n) = opt { n } else { 7 }; // hit
    let _ = match opt { Some(n) => n, None => 0 };
    let _ = match opt { Some(n) => n+1, None => 7 };
    let _ = if let Ok(n) = result { n } else { 8 };
    let _ = match result { Ok(n) => n, Err(_) => 8 };
    let _ = if let Ok(n) = result { n } else { 6 }; // hit
    let _ = match copy { Err(_) => 4, Ok(n) => n }; // hit
    let _ = if let Ok(n) = copy { n } else { 5 }; // hit
    let _ = copy;
    let _ = match other { Custom::Ok(n) => n, Custom::Err(_) => 7 };
}
fn borrowed(x: Option<&str>) -> &str {
    let _ = match x { Some(s) => s, None => "missing" }; // hit
    let _: &str = match x { Some(s) => s, None => "missing" };
    match x { Some(s) => s, None => "missing" }
}
fn nested<'a>(x: Option<&'a &'a str>) -> &'a str {
    let _ = match x { Some(s) => s, None => "missing" };
    match x { Some(s) => s, None => "missing" }
}
fn coerce(x: Option<&String>) -> &str {
    let _ = match x { Some(s) => s, None => "missing" };
    match x { Some(s) => s, None => "missing" }
}
#[allow(clippy::manual_unwrap_or_default)]
fn zero(opt: Option<i32>) -> i32 {
    if let Some(n) = opt { n } else { 0 } // hit
}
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
    require("driver suggestions", Counter(s for (s, m) in expected.elements()), Counter(s for s, g in fixes.elements()
            if len(g) == 1 and all(e[-1] == "MachineApplicable" for e in g)))
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
    require("fallback edits", fixes, groups(report, "main.rs"))
    return source, report


def pinned(report, level):
    fixture = CACHE / PATH
    stderr = fixture.with_suffix(".stderr").read_text()
    expected = Counter((int(line), int(col), msg, level) for msg, line, col in re.findall(
        r"^error: (this pattern reimplements `(?:Option|Result)::unwrap_or`)\n +--> tests/ui/manual_unwrap_or.rs:(\d+):(\d+)", stderr, re.M))
    actual = Counter((r["line"], r["column"], r["message"], r["severity"])
                     for r in report["diagnostics"] if r["code"] == LINT and r["path"] == PATH)
    if expected.total() != 20:
        raise ValueError(expected)
    require("pinned fallback sites", expected, actual)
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
        raise ValueError("applied fallback edits differ from pinned fixed source")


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
        changed = SOURCE.replace("else { 6 }; // hit", "else { 6 }; drop(result);")
        edits(root, verify(folder, root, SOURCE), verify(folder, root, changed), clippy=True)
