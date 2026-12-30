"""Compare Option filter predicates and replacement groups."""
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

LINT = "clippy::manual_filter"
PATH = "ui/manual_filter.rs"
PATHS = (PATH, "ui/manual_filter_unfixable.rs")
SOURCE = """#![warn(clippy::manual_filter)]
#![allow(unused, deprecated)]
enum Custom { Some(i32), None }
unsafe fn valid(v: i32) -> bool { v > 3 }
fn sample(x: Option<i32>, text: Option<String>, cutoff: i32) {
    match x { Some(n) => if n < cutoff { None } else { Some(n) }, None => None }; // hit
    match x { Some(ref n) => if *n != 0 { Some(n) } else { None }, _ => None }; // hit
    match text { Some(s) => if s.is_empty() { None } else { Some(s) }, None => None }; // hit
    if let Some(n) = x { if n > 1 { Some(n) } else { None } } else { None }; // hit
    x.and_then(move |n| if n == cutoff { None } else { Some(n) }); // hit
    x.and_then(|n| unsafe { if valid(n) { Some(n) } else { None } }); // hit
    x.and_then(|n| { /* keep */ if n > 8 { Some(n) } else { None } }); // hit
    match x { Some(n) => if n > 0 { Some(n+1) } else { None }, None => None };
    match x { Some(n) => if n > 0 { Some(n) } else { drop(n); None }, None => None };
    match Custom::Some(1) { Custom::Some(n) => if n > 0 { Some(n) } else { None }, Custom::None => None };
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
            if len(g) == 1 and all(e[-1] == ("MaybeIncorrect" if "keep" in source.splitlines()[s.line-1] else "MachineApplicable") for e in g)))
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
    require("filter edits", fixes, groups(report, "main.rs"))
    return source, report


def pinned(report, level):
    for path in PATHS:
        compare_file(report, level, path)


def compare_file(report, level, path):
    fixture = CACHE / path
    stderr = fixture.with_suffix(".stderr").read_text()
    expected = Counter((int(line), int(col), msg, level) for msg, line, col in re.findall(
        r"^error: (manual implementation of `Option::filter`)\n +--> tests/ui/manual_filter(?:_unfixable)?[.]rs:(\d+):(\d+)", stderr, re.M))
    actual = Counter((r["line"], r["column"], r["message"], r["severity"])
                     for r in report["diagnostics"] if r["code"] == LINT and r["path"] == path)
    if expected.total() != (20 if path == PATH else 1):
        raise ValueError(expected)
    require("pinned filter sites", expected, actual)
    fixes = groups(report, path)
    if path != PATH:
        require("comment preservation", [("filter(|&x| x < 10)", "MaybeIncorrect")],
                [(edit[-2], edit[-1]) for _, group in fixes.elements() for edit in group])
        return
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
        raise ValueError("applied filter edits differ from pinned fixed source")


def profiles():
    from replay_binaries import require_worker
    from ui_scan import prepare
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        root = Path(temp).resolve()
        prepare(CACHE, root, list(PATHS))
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
        changed = SOURCE.replace('n < cutoff { None } else { Some(n) }, None => None }; // hit',
                                 'n < cutoff { None } else { Some(n+1) }, None => None };')
        edits(root, verify(folder, root, SOURCE), verify(folder, root, changed), clippy=True)
