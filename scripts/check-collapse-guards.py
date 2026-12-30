"""Check grouped guard edits against fixed source and independent driver output."""
from collections import Counter
import json
from pathlib import Path
import re
import sys
import tempfile

from clippy_tree import CACHE
from nagz_differential import Finding
from project_edits import scan_groups
from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::collapsible_match"
PATH = "ui/collapsible_match_fixable.rs"
SOURCE = """#![allow(dead_code, unused_parens, clippy::single_match)]
use std::hint::black_box;
fn run(v: Option<i32>, a: i32, b: bool) {
    let _ = match v { Some(x) => if x > 0 { x } else { 0 }, _ => 0 }; // hit
    let _ = match v { Some(x) if x > 0 || b => if x > 2 || b { x } else { 0 }, _ => 0 }; // hit
    match a { 0 | 2 => if b { black_box(1); }, _ => () } // hit
    match v { Some(x) => { (if x > 0 { black_box(x); }) }, _ => {} } // hit
    let _ = match v {
        Some(x) => {
            if x == 9 { x } else { 0 } // hit
        },
        _ => 0,
    };
    let _ = match v { Some(x) => if x > 0 { x } else { 1 }, _ => 0 };
    let _ = match a { 1 => if b { 1 } else { 0 }, 2 => 3, _ => 0 };
    let _ = match a { 1 => { black_box(1); if b { 1 } else { 0 } }, _ => 0 };
}
fn consume(_: String) -> bool { true }
fn moved(v: Option<String>) {
    match v { Some(x) => if consume(x) { black_box(1); }, _ => () }
}
fn main() {}
"""


def pinned(report, level):
    fixture = CACHE / PATH
    expected = Counter((int(line), int(col), message, level) for message, line, col in re.findall(
        rf"^error: (.+)\n +--> tests/{re.escape(PATH)}:(\d+):(\d+)",
        fixture.with_suffix(".stderr").read_text(), re.M))
    if sorted(site[0] for site in expected) != [8, 16, 26, 39, 52, 59, 71, 76]:
        raise ValueError(expected)
    rows = [r for r in report["diagnostics"] if r["code"] == LINT and r["path"] == PATH]
    require("sites", expected, Counter((r["line"], r["column"], r["message"], r["severity"]) for r in rows))
    text = fixture.read_text()
    lines = text.splitlines(keepends=True)

    def offset(point):
        line, col = point
        if not 1 <= line <= len(lines) or col > len(lines[line-1]) + 1:
            raise ValueError(point)
        return sum(map(len, lines[:line-1])) + col - 1

    changes = []
    for row in rows:
        group, = scan_groups(row, lambda name: name)
        for path, start, end, replacement, applicability in group:
            if path != PATH or applicability != "MachineApplicable":
                raise ValueError(group)
            changes.append((offset(start), offset(end), replacement))
    limit = len(text)
    for start, end, replacement in sorted(changes, reverse=True):
        if end > limit:
            raise ValueError("overlapping edits")
        text = text[:start] + replacement + text[end:]
        limit = start
    if text != fixture.with_suffix(".fixed").read_text():
        raise ValueError(("different guard replacements", changes))


def verify(folder, root, source):
    fixes = Counter()
    expected = driver(folder, source, {LINT}, suggestions=fixes)
    marked = Counter(i for i, line in enumerate(source.splitlines(), 1) if line.endswith("// hit"))
    require("driver controls", marked, Counter(s.line for s in locations(expected).elements()))
    require("machine groups", locations(expected), Counter(site for site, group in fixes.elements()
            if len(group) > 1 and all(part[-1] == "MachineApplicable" for part in group)))
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
    actual = Counter((Finding(LINT, row["path"], row["line"], row["column"], row["severity"]), group)
                     for row in report["diagnostics"] if row["code"] == LINT
                     for group in scan_groups(row, lambda name: name))
    require("guard edits", fixes, actual)
    return source, report


if __name__ == "__main__":
    if len(sys.argv) > 1:
        pinned(json.loads(Path(sys.argv[1]).read_bytes()), sys.argv[2])
    else:
        with tempfile.TemporaryDirectory(dir="scratch") as temp:
            folder = Path(temp).resolve()
            root = package(folder)
            changed = SOURCE.replace("else { 0 }, _ => 0 }; // hit", "else { 0 }, _ => 1 };", 1)
            edits(root, verify(folder, root, SOURCE), verify(folder, root, changed), clippy=True)
