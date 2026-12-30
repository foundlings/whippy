"""Compare occupied and vacant map entry branches with Clippy and pinned fixes."""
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

LINT = "clippy::map_entry"
PATH = "ui/entry_with_else.rs"


def equal(label, expected, observed):
    if expected != observed:
        raise ValueError((label, expected, observed))


def pinned(report, level):
    fixture = CACHE / PATH
    stderr = fixture.with_suffix(".stderr").read_text()
    sites = {(int(line), int(column)): message for message, line, column in re.findall(
        r"^error: (.+)\n +--> tests/ui/entry_with_else.rs:(\d+):(\d+)", stderr, re.M)}
    equal("pinned lines", [13, 20, 27, 34, 41, 48, 55], sorted(i for i, _ in sites))
    rows = [r for r in report["diagnostics"] if r["code"] == LINT and r["path"] == PATH]
    require("primary locations", Counter(sites.keys()), Counter((r["line"], r["column"]) for r in rows))
    source = fixture.read_text().splitlines(keepends=True)
    for row in sorted(rows, key=lambda r: -r["line"]):
        start = row["line"], row["column"]
        equal("message", sites[start], row["message"])
        equal("level", level, row["severity"])
        group, = scan_groups(row, lambda name: name)
        (path, begin, end, replacement, applicability), = group
        equal("edit", (PATH, start, "MachineApplicable"), (path, begin, applicability))
        closing = next(i for i in range(start[0], len(source))
                       if source[i].rstrip() in ("    }", "    };"))
        equal("edit end", (closing + 1, 6), end)
        first, last = begin[0] - 1, end[0] - 1
        source[first:last + 1] = [source[first][:begin[1]-1] + replacement + source[last][end[1]-1:]]
    equal("fixed source", fixture.with_suffix(".fixed").read_text(), "".join(source))


SOURCE = """#![allow(dead_code)]
use std::collections::HashMap;
struct Other;
impl Other {
    fn contains_key(&self, _: &i32) -> bool { false }
    fn insert(&mut self, _: i32, _: i32) {}
}
fn log() {}
fn run(a: &mut HashMap<i32, i32>, b: &mut HashMap<i32, i32>, k: i32, j: i32, fake: &mut Other) {
    if a.contains_key(&k) { a.insert(k, 1); } else { a.insert(k, 2); } // hit
    if !a.contains_key(&k) { log(); } else { a.insert(k, 3); } // hit
    if !a.contains_key(&k) { a.insert(k, 4); } else { log(); } // hit
    if a.contains_key(&k) { log(); a.insert(k, 5) } else { None }; // hit
    if !a.contains_key(&k) { a.insert(j, 6); } else { log(); }
    if !a.contains_key(&k) { b.insert(k, 7); } else { log(); }
    if !fake.contains_key(&k) { fake.insert(k, 8); } else { log(); }
    if !a.contains_key(&k) { let k = j; a.insert(k, 9); } else { log(); }
    if !a.contains_key(&k) { a.clear(); a.insert(k, 10); } else { log(); }
}
fn main() {}
"""


def verify(folder, root, source, options=()):
    fixes = Counter()
    expected = driver(folder, source, {LINT}, suggestions=fixes, options=options)
    marked = Counter(i for i, line in enumerate(source.splitlines(), 1) if line.endswith("// hit"))
    require("driver controls", marked, Counter(s.line for s in locations(expected).elements()))
    require("machine edits", locations(expected), Counter(site for site, group in fixes.elements()
            if len(group) == 1 and group[0][-1] == "MachineApplicable"))
    report = check(root, source, {LINT}, expected, messages=True, clippy=True, options=options)
    actual = Counter((Finding(LINT, row["path"], row["line"], row["column"], row["severity"]), group)
                     for row in report["diagnostics"] if row["code"] == LINT
                     for group in scan_groups(row, lambda name: name))
    require("map edits", fixes, actual)
    return source, report


if __name__ == "__main__":
    if len(sys.argv) > 1:
        pinned(json.loads(Path(sys.argv[1]).read_bytes()), sys.argv[2])
    else:
        with tempfile.TemporaryDirectory(dir="scratch") as temp:
            folder = Path(temp).resolve()
            root = package(folder)
            changed = SOURCE.replace("a.insert(k, 4); } else { log(); } // hit",
                                     "a.insert(j, 4); } else { log(); }")
            edits(root, verify(folder, root, SOURCE), verify(folder, root, changed), clippy=True)
