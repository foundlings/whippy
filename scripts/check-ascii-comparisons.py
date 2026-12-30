"""Compare ASCII comparison sites, borrows and machine edits."""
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

LINT = "clippy::manual_ignore_case_cmp"
PATH = "ui/manual_ignore_case_cmp.rs"
PATHS = (PATH,)
SOURCE = """#![warn(clippy::manual_ignore_case_cmp)]
#![allow(unused, deprecated)]
use std::ffi::{OsStr, OsString};
struct Custom;
impl Custom { fn to_ascii_lowercase(&self) -> String { String::new() } }
fn sample(c: char, b: u8, s: &str, t: String, bytes: &[u8], v: Vec<u8>, os: &OsStr, owned: OsString) {
    let _ = c.to_ascii_uppercase() != 'Q'; // hit
    let _ = b'z' == b.to_ascii_lowercase(); // hit
    let _ = s.to_ascii_uppercase() == t.to_ascii_uppercase(); // hit
    let _ = t.to_ascii_lowercase() != s.to_ascii_lowercase(); // hit
    let _ = bytes.to_ascii_lowercase() == v.to_ascii_lowercase(); // hit
    let _ = v.to_ascii_uppercase() != bytes.to_ascii_uppercase(); // hit
    let _ = os.to_ascii_uppercase() == owned.to_ascii_uppercase(); // hit
    let _ = owned.to_ascii_lowercase() != os.to_ascii_lowercase(); // hit
    let _ = t.to_ascii_lowercase() == s.to_ascii_uppercase();
    let _ = Custom.to_ascii_lowercase() == "other";
    let _ = Custom.to_ascii_lowercase() == t.to_ascii_lowercase();
    let _ = s.to_lowercase() == t.to_lowercase();
    macro_rules! pick { ($x:expr) => { $x.0 }; }
    let pair = (s,);
    let _ = pick!(pair).to_ascii_lowercase() == "abc"; // hit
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
    require("ASCII edits", fixes, groups(report, "main.rs"))
    return source, report


def pinned(report, level):
    fixture = CACHE / PATH
    stderr = fixture.with_suffix(".stderr").read_text()
    expected = Counter((int(line), int(col), msg, level) for msg, line, col in re.findall(
        r"^error: (manual case-insensitive ASCII comparison)\n +--> tests/ui/manual_ignore_case_cmp.rs:(\d+):(\d+)", stderr, re.M))
    actual = Counter((r["line"], r["column"], r["message"], r["severity"])
                     for r in report["diagnostics"] if r["code"] == LINT and r["path"] == PATH)
    if expected.total() != 51:
        raise ValueError(expected)
    require("pinned ASCII sites", expected, actual)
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
        raise ValueError("applied ASCII edits differ from pinned fixed source")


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
        changed = SOURCE.replace('bytes.to_ascii_lowercase() == v.to_ascii_lowercase(); // hit',
                                 'bytes.to_ascii_lowercase() == v.to_ascii_uppercase();')
        edits(root, verify(folder, root, SOURCE), verify(folder, root, changed), clippy=True)
