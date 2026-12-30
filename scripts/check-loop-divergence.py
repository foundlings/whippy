"""Compare loop exits, iterator reductions and their edits with the pinned driver."""
from collections import Counter
from pathlib import Path
import tempfile
import re
import json
import sys

from clippy_tree import CACHE

from nagz_differential import Finding
from project_edits import scan_groups
from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::never_loop"
SOURCE = """#![deny(clippy::never_loop)]
#![allow(unreachable_code, unused, clippy::empty_loop)]
fn stop() -> ! { panic!() }
fn exit() {
    loop { stop(); } // hit
    loop { unimplemented!() } // hit
    loop { panic!("finished"); } // hit
    loop { todo!() }
}
fn nested() {
    'outer: for _ in 0..4 { // hit
        loop { // hit
            println!("done");
            break 'outer;
        }
    }
    loop { loop {} } // hit
}
fn maybe(b: bool) {
    'again: loop {
        loop { if b { continue 'again; } break; } // hit
        return;
    }
    loop { if b { stop(); } }
    loop { let _ = b && stop(); }
    loop { continue; stop(); }
}
fn closure() {
    let finish = || Some(panic!());
    loop { finish().unwrap(); } // hit
    let normal = || Some(1);
    loop { normal().unwrap(); }
}
fn custom() {
    macro_rules! panic { () => { () } }
    loop { panic!(); }
}
struct Local;
impl Local { fn for_each(&self, _: impl Fn(i32)) {} }
fn reduce() {
    (1..4).for_each(|n| { panic!("{n}"); }); // hit
    (1..4).for_each(|_| { return; });
    (1..4).for_each(|n| { let _ = n; });
    Local.for_each(|_| { panic!(); });
}
fn main() {}
"""


def verify(folder, root, source):
    fixes = Counter()
    expected = driver(folder, source, {LINT}, suggestions=fixes)
    marked = Counter(i for i, line in enumerate(source.splitlines(), 1) if line.endswith("// hit"))
    require("driver controls", marked, Counter(s.line for s in locations(expected).elements()))
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
    actual = Counter((Finding(LINT, row["path"], row["line"], row["column"], row["severity"]), group)
                     for row in report["diagnostics"] if row["code"] == LINT
                     for group in scan_groups(row, lambda name: name))
    require("loop suggestions", fixes, actual)
    return source, report



PATHS = ("ui/never_loop.rs", "ui/crashes/ice-360.rs", "ui/never_loop_iterator_reduction.rs")


def pinned(report, denied):
    expected = Counter()
    for path in PATHS:
        stderr = (CACHE / path).with_suffix(".stderr").read_text()
        severity = "warning" if not denied and path == PATHS[2] else "error"
        for message, line, col in re.findall(
                r"^error: (this loop never actually loops|this iterator reduction never loops .*)\n"
                r" +--> tests/" + re.escape(path) + r":(\d+):(\d+)", stderr, re.M):
            expected[path, int(line), int(col), severity, message] += 1
    if expected.total() != 40:
        raise ValueError(expected)
    actual = Counter()
    fixes = Counter()
    for row in report["diagnostics"]:
        if row["code"] != LINT or row["path"] not in PATHS:
            continue
        path = row["path"]
        actual[path, row["line"], row["column"], row["severity"], row["message"]] += 1
        for group in scan_groups(row, lambda name: name):
            fixes[path, row["line"], group] += 1
    require("pinned loop sites", expected, actual)
    wanted = Counter()
    for line in (485, 494):
        wanted[PATHS[0], line, ((PATHS[0], (line, 5), (line, 26),
                                "if let Some(_) = (0..100).next()", "HasPlaceholders"),)] += 1
    wanted[PATHS[2], 7, ((PATHS[2], (7, 5), (12, 7),
                          "if let Some(x) = [0, 1].into_iter().next() { ... }", "MaybeIncorrect"),)] += 1
    require("loop edit groups", wanted, fixes)


if __name__ == "__main__":
    if len(sys.argv) > 1:
        pinned(json.loads(Path(sys.argv[1]).read_bytes()), "--denied" in sys.argv)
        sys.exit(0)
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        folder = Path(temp).resolve()
        root = package(folder)
        changed = SOURCE.replace("Some(panic!())", "Some(3)").replace("finish().unwrap(); } // hit", "finish().unwrap(); }")
        edits(root, verify(folder, root, SOURCE), verify(folder, root, changed), clippy=True)
