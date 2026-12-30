"""Compare explicit counter rewrites and edit applicability with Clippy."""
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

LINT = "clippy::explicit_counter_loop"
SOURCE = """#![allow(unused, clippy::useless_vec)]
fn run(data: &mut [u8]) {
    let mut count = 2;
    count = 0;
    for x in &mut *data { *x += 1; count += 1; } // hit
    let mut count: u32 = 0;
    'outer: for x in &*data { if *x == 0 { break 'outer; } count += 1; } // hit
    let mut base = 10;
    for _ in 0..8 { base += 1; } // hit
    let mut i = 0;
    for x in 1..8 { println!("{i}"); i += 1; if x > 4 { continue; } } // hit
    let mut j = 0;
    for x in 0..3 { if x > 0 { j += 1; } }
    let mut k = 0;
    for x in 0..4 { k += 1; }
    println!("{k}");
    let mut n = 0;
    for x in 0..5 { if x == 1 { continue; } n += 1; }
    let mut m = 0;
    for x in 0..6 { let _ = &mut m; m += 1; }
    let mut t = 0;
    for x in 0..7 { t += 1; t += 1; }
    let mut z = 0;
    for x in 0..8 { let mut z = 0; z += 1; }
}
fn copy(src: &[u8], dst: &mut [u8]) {
    let mut offset = 1;
    for i in 0..src.len() { dst[offset] = src[i]; offset += 1; }
}
fn main() {}
"""


def verify(folder, root, source):
    fixes = Counter()
    expected = driver(folder, source, {LINT}, suggestions=fixes)
    marked = Counter(i for i, line in enumerate(source.splitlines(), 1) if line.endswith("// hit"))
    require("driver controls", marked, Counter(s.line for s in locations(expected).elements()))
    require("counter edits", locations(expected), Counter(site for site, group in fixes.elements()
            if len(group) == 1 and group[0][-1] == "MaybeIncorrect"))
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
    actual = Counter((Finding(LINT, row["path"], row["line"], row["column"], row["severity"]), group)
                     for row in report["diagnostics"] if row["code"] == LINT
                     for group in scan_groups(row, lambda name: name))
    require("counter edits", fixes, actual)
    return source, report


PATH = "ui/explicit_counter_loop.rs"


def pinned(report, level):
    fixture = CACHE / PATH
    text = fixture.with_suffix(".stderr").read_text()
    expected = Counter()
    for msg, line, col, carets, edit in re.findall(
            r"^error: (the variable .+)\n +--> tests/ui/explicit_counter_loop.rs:(\d+):(\d+)\n"
            r"[^\n]*\n[^\n]*\n +\| +(\^+) help: consider using: `(.+)`", text, re.M):
        start = int(line), int(col)
        end = int(line), int(col) + len(carets)
        expected[(start, msg, level, ((PATH, start, end, edit, "MaybeIncorrect"),))] += 1
    if expected.total() != 18:
        raise ValueError(expected)
    actual = Counter()
    for row in report["diagnostics"]:
        if row["code"] == LINT and row["path"] == PATH:
            group, = scan_groups(row, lambda name: name)
            actual[((row["line"], row["column"]), row["message"], row["severity"], group)] += 1
    require(PATH, expected, actual)


if __name__ == "__main__":
    if len(sys.argv) > 1:
        pinned(json.loads(Path(sys.argv[1]).read_bytes()), sys.argv[2])
        sys.exit(0)
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        folder = Path(temp).resolve()
        root = package(folder)
        changed = SOURCE.replace("count = 0;", "count = 3;")
        edits(root, verify(folder, root, SOURCE), verify(folder, root, changed), clippy=True)
