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


VACANT = """#![allow(dead_code)]
use std::collections::{HashMap, BTreeMap};
struct Other;
impl Other {
    fn contains_key(&self, _: &i32) -> bool { false }
    fn insert(&mut self, _: i32, _: i32) {}
}
fn compute() -> i32 { 4 }
fn run(m: &mut HashMap<i32,i32>, tree: &mut BTreeMap<i32,i32>, fake: &mut Other, k: i32, j: i32) {
    if !m.contains_key(&k) { m.insert(k, compute()); } // hit
    if !m.contains_key(&k) { compute(); m.insert(k, 2); } // hit
    if !m.contains_key(&k) { if j > 0 { m.insert(k, 3); } else { m.insert(k, 4); return; } } // hit
    if !tree.contains_key(&k) { tree.insert(k, 5); compute(); } // hit
    if !m.contains_key(&k) { let pair = (String::new(), 7); let _s = pair.0; m.insert(k, pair.1); } // hit
    if !m.contains_key(&k) { let v = compute(); m.insert(k, v); } // hit
    if !m.contains_key(&k) { if j > 0 { m.insert(k, 1) } else { None }; } // hit
    if !m.contains_key(&k) { m.insert(j, 8); }
    if !m.contains_key(&k) { tree.insert(k, 9); }
    if !m.contains_key(&k) { let k = j; m.insert(k, 10); }
    if !m.contains_key(&k) { let _ = m.len(); m.insert(k, 11); }
    if !fake.contains_key(&k) { compute(); fake.insert(k, 12); }
    if !m.contains_key(&k) { for _ in 0..2 { m.insert(k, 13); } }
}
fn main() {}
"""


def vacant(report, level):
    for name, targets in (("entry", {23, 29, 39, 49, 60, 67, 80, 91, 159, 193, 284}),
                          ("entry_btree", {9})):
        path = f"ui/{name}.rs"
        fixture = CACHE / path
        source = fixture.read_text().splitlines(keepends=True)
        fixed = fixture.with_suffix(".fixed").read_text()
        sites = {(int(i), int(j)): msg for msg, i, j in re.findall(
            rf"^error: (.+)\n +--> tests/{re.escape(path)}:(\d+):(\d+)",
            fixture.with_suffix(".stderr").read_text(), re.M)}
        rows = [r for r in report["diagnostics"] if r["code"] == LINT and r["path"] == path]
        require(path, Counter(sites.keys()), Counter((r["line"], r["column"]) for r in rows))
        if name == "entry":
            # The macro diagnostic is already present. Its edit is outside this check.
            fixed = fixed.replace("    m.entry(m!(k)).or_insert_with(|| m!(v));\n", "".join(source[125:129]))
        checked = set()
        for row in sorted(rows, key=lambda r: -r["line"]):
            start = row["line"], row["column"]
            equal("message", sites[start], row["message"])
            equal("severity", level, row["severity"])
            if start[0] not in targets:
                continue
            checked.add(start[0])
            closing = next(i for i in range(start[0], len(source)) if source[i].rstrip() == "    }")
            group, = scan_groups(row, lambda name: name)
            (file, begin, end, replacement, applicability), = group
            equal("edit span", (path, start, (closing + 1, 6), "MachineApplicable"),
                  (file, begin, end, applicability))
            source[start[0]-1:closing+1] = ["    " + replacement + "\n"]
        equal("target set", targets, checked)
        equal("vacant fixes", fixed, "".join(source))


REUSED = """#![allow(dead_code)]
use std::collections::HashMap;
fn consume(_: String) {}
struct Table { values: HashMap<String, usize>, spare: Option<Box<Table>> }
impl Table {
    fn assign(&mut self, k: String) {
        if !self.values.contains_key(&k) { self.values.insert(k, 1); } else if let Some(t) = &mut self.spare { t.assign(k); } // hit
    }
    fn reject(&mut self, k: String) -> Result<(), String> {
        if self.values.contains_key(&k) { self.values.insert(k, 2); } else { return Err(k); } // hit
        Ok(())
    }
}
fn update(m: &mut HashMap<String, usize>, k: String) {
    if m.contains_key(&k) { *m.get_mut(&k).unwrap() += 1; } else { m.insert(k, 3); } // hit
}
#[derive(PartialEq, Eq, Hash)]
struct Label(String);
fn keep(m: &mut HashMap<Label, usize>, k: Label) {
    if !m.contains_key(&k) { m.insert(k, 4); } else { drop(k); } // hit
}
struct Other;
impl Other {
    fn contains_key(&self, _: &String) -> bool { false }
    fn insert(&mut self, _: String, _: usize) {}
}
fn quiet(m: &mut HashMap<String, usize>, fake: &mut Other, j: String) {
    let k = String::new();
    if !fake.contains_key(&k) { fake.insert(k, 1); } else { consume(k); }
    let k = String::new();
    if !m.contains_key(&k) { m.insert(j, 2); } else { consume(k); }
    let k = String::new();
    if !m.contains_key(&k) { let k = String::new(); m.insert(k, 3); } else { consume(k); }
    let k = String::new();
    if !m.contains_key(&k) { m.clear(); m.insert(k, 4); } else { consume(k); }
    let k = String::new();
    if m.contains_key(&k) { m.insert(k, 5); } else { consume(k); m.insert(String::new(), 6); }
}
fn main() {}
"""


def reused(report, level):
    path = "ui/entry_unfixable.rs"
    stderr = (CACHE / path).with_suffix(".stderr").read_text()
    sites = {(int(i), int(j)): msg for msg, i, j in re.findall(
        rf"^error: (.+)\n +--> tests/{re.escape(path)}:(\d+):(\d+)", stderr, re.M)}
    equal("reused key lines", [26, 41, 79], sorted(i for i, _ in sites))
    rows = [r for r in report["diagnostics"] if r["code"] == LINT and r["path"] == path]
    require(path, Counter(sites.keys()), Counter((r["line"], r["column"]) for r in rows))
    for row in rows:
        equal("message", sites[row["line"], row["column"]], row["message"])
        equal("level", level, row["severity"])
        equal("no key move", [], row.get("suggestions", []))


def verify(folder, root, source, options=(), *, diagnostic_only=False):
    fixes = Counter()
    expected = driver(folder, source, {LINT}, suggestions=fixes, options=options)
    marked = Counter(i for i, line in enumerate(source.splitlines(), 1) if line.endswith("// hit"))
    require("driver controls", marked, Counter(s.line for s in locations(expected).elements()))
    if diagnostic_only:
        require("no driver edits", Counter(), fixes)
    else:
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
        report = json.loads(Path(sys.argv[1]).read_bytes())
        pinned(report, sys.argv[2])
        vacant(report, sys.argv[2])
        reused(report, sys.argv[2])
    else:
        with tempfile.TemporaryDirectory(dir="scratch") as temp:
            folder = Path(temp).resolve()
            root = package(folder)
            mismatch = REUSED.replace("m.insert(k, 3); } // hit", "m.insert(String::new(), 3); }")
            edits(root, verify(folder, root, REUSED, diagnostic_only=True),
                  verify(folder, root, mismatch, diagnostic_only=True), clippy=True)
            other_key = VACANT.replace("m.insert(k, compute()); } // hit", "m.insert(j, compute()); }")
            edits(root, verify(folder, root, VACANT), verify(folder, root, other_key), clippy=True)
            changed = SOURCE.replace("a.insert(k, 4); } else { log(); } // hit",
                                     "a.insert(j, 4); } else { log(); }")
            edits(root, verify(folder, root, SOURCE), verify(folder, root, changed), clippy=True)
