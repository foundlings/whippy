"""Compare verified emptiness methods, local macro bounds and exact edits."""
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

LINT = "clippy::len_zero"
PATHS = ("ui/len_zero.rs", "ui/len_zero_ranges.rs")
SOURCE = """#![warn(clippy::len_zero)]
#![allow(unused)]
struct Bag;
impl Bag {
    fn len(&self) -> usize { 2 }
    fn is_empty(&self) -> bool { self.len() == 0 }
}
trait Count { fn len(&self) -> usize; fn is_empty(&self) -> bool; }
struct Missing;
impl Missing { fn len(&self) -> usize { 1 } }
struct Wrong;
impl Wrong {
    fn len(&self) -> usize { 1 }
    fn is_empty(&self, _: usize) -> bool { false }
}
struct Recursive;
impl std::ops::Deref for Recursive {
    type Target = Self;
    fn deref(&self) -> &Self { self }
}
impl PartialEq<&str> for Recursive { fn eq(&self, _: &&str) -> bool { false } }
macro_rules! number { ($n:literal) => { $n }; }
macro_rules! computed { () => { 1 - 1 }; }
macro_rules! length { ($v:ident) => { $v.len() }; }
fn sample(b: Bag, c: &dyn Count, it: &dyn ExactSizeIterator<Item=u8>) {
    let _ = b.len() == 0; // bag hit
    let _ = 0 < b.len(); // bag hit
    let _ = (1 <= b.len()).then_some(4); // bag hit
    let _ = b.len() < 1; // bag hit
    let _ = b.len() != number!(0); // bag hit
    let _ = number!(1) > b.len(); // bag hit
    let _ = c.len() != 0; // hit
    let _ = (0..4).len() == 0; // hit
    let _ = Missing.len() == 0;
    let _ = Wrong.len() > 0;
    let _ = it.len() == 0;
    let _ = b.len() == 1;
    let _ = b.len() == number!(1);
    let _ = b.len() == computed!();
    let _ = length!(b) == 0;
    let _ = Recursive == "";
}
#[clippy::msrv = "1.46.0"]
fn old() { let _ = (0..4).len() == 0; }
fn main() {}
"""


def groups(report, path):
    return Counter((Finding(LINT, path, row["line"], row["column"], row["severity"]), group)
                   for row in report["diagnostics"] if row["code"] == LINT and row["path"] == path
                   for group in scan_groups(row, lambda name: name))


def verify(folder, root, source):
    fixes = Counter()
    expected = driver(folder, source, {LINT}, suggestions=fixes)
    marked = Counter(i for i, line in enumerate(source.splitlines(), 1) if line.endswith(" hit"))
    require("driver sites", marked, Counter(s.line for s in locations(expected).elements()))
    require("driver suggestions", locations(expected), Counter(s for s, g in fixes.elements()
            if len(g) == 1 and g[0][-1] == ("MaybeIncorrect" if "(0..4)" in source.splitlines()[s.line-1] else "MachineApplicable")))
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
    require("length edits", fixes, groups(report, "main.rs"))
    return source, report


def pinned(report, level):
    for path, count in zip(PATHS, (19, 2), strict=True):
        fixture = CACHE / path
        stderr = fixture.with_suffix(".stderr").read_text()
        expected = Counter((int(line), int(col), msg, level) for msg, line, col in re.findall(
            r"^error: (length comparison to (?:zero|one))\n +--> tests/" +
            re.escape(path) + r":(\d+):(\d+)", stderr, re.M))
        actual = Counter((r["line"], r["column"], r["message"], r["severity"])
                         for r in report["diagnostics"] if r["code"] == LINT and r["path"] == path)
        if expected.total() != count:
            raise ValueError(expected)
        require("pinned length comparisons", expected, actual)
        apply(fixture, expected, groups(report, path))


def apply(fixture, expected, fixes):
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
        if path != str(fixture.relative_to(CACHE)) or app != ("MaybeIncorrect" if fixture.stem == "len_zero_ranges" else "MachineApplicable") or not 0 <= start <= end <= boundary:
            raise ValueError((path, start, end, app))
        text = text[:start] + replacement + text[end:]
        boundary = start
    fixed = fixture.with_suffix(".fixed").read_text().splitlines(keepends=True)
    affected = {line for line, _, _, _ in expected}
    if text != "".join(new if i in affected else old for i, (old, new) in
                       enumerate(zip(lines, fixed, strict=True), 1)):
        raise ValueError("applied length edits differ from pinned fixed source")


def profiles():
    from replay_binaries import require_worker
    from ui_scan import prepare
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        root = Path(temp).resolve()
        prepare(CACHE, root, PATHS)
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
        changed = SOURCE.replace("fn is_empty(&self) -> bool { self.len() == 0 }",
                                 "fn vacant(&self) -> bool { false }").replace("// bag hit", "")
        edits(root, verify(folder, root, SOURCE), verify(folder, root, changed), clippy=True)
        # Incomplete editor input can force method lookup through a Deref cycle.
        # The driver rejects this source, so check only Whippy's bounded fallback.
        cycle = """struct Loop;
impl std::ops::Deref for Loop {
    type Target = Self;
    fn deref(&self) -> &Self { self }
}
fn main() { let _ = Loop.len() == 0; }
"""
        check(root, cycle, {LINT}, Counter(), messages=True, clippy=True)
