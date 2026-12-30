"""Compare late initialization with the pinned driver and served edits."""
from collections import Counter
from pathlib import Path
import re
import tempfile

from clippy_tree import CACHE
from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::needless_late_init"
PATHS = ("ui/needless_late_init.rs",)
SOURCE = """#![allow(unused)]
#![warn(clippy::needless_late_init)]
struct Guard;
impl Drop for Guard { fn drop(&mut self) {} }
fn cases(flag: bool) {
    let typed: u32; // hit
    let gap = 2;
    typed = gap;
    let answer; // hit
    if flag { answer = typed; } else { return; }
    let blocked;
    let earlier = Guard;
    blocked = Guard;
    let allowed; // hit
    let plain = Vec::<u32>::new();
    allowed = Guard;
    let nested;
    let values = Vec::<Guard>::new();
    nested = Guard;
    let shadow: i32;
    let shadow = 1;
    let partial;
    if flag { partial = 1; }
    let mut read = 1;
    let before = read;
    read = 2;
    let a;
    let b;
    if flag { a = 1; b = 2; } else { a = 3; b = 4; } // hit
    let c;
    let d;
    if flag { c = 1; d = 2; } else { d = 3; c = 4; }
    let e;
    let f; // hit
    if flag { e = 1; f = e; } else { e = 3; f = e; }
    let g;
    let h;
    if flag { g = 1; h = 2; } else { g = 3; }
    let i: i32;
    let j;
    if flag { i = 1; j = 2; } else { i = 3; j = 4; }
}
mod custom {
    struct Vec;
    impl Drop for Vec { fn drop(&mut self) {} }
    fn test() {
        let late;
        let between = Vec;
        late = super::Guard;
    }
}
fn main() {}
"""


def verify(folder, root, source):
    companions = Counter()
    expected = driver(folder, source, {LINT}, paired_primary=(LINT, companions),
                      companion_count={0, 1})
    require("assignment spans", Counter((i, 5) for i, line in enumerate(source.splitlines(), 1)
                                        if line.strip() == "typed = gap;" or
                                        (line.strip() == "allowed = Guard;" and "let allowed; // hit" in source)),
            companions)
    require("driver markers", Counter(i for i, line in enumerate(source.splitlines(), 1)
                                     if line.endswith("// hit")),
            Counter(s.line for s in locations(expected).elements()))
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
    return source, report


def pinned(report, level):
    path, = PATHS
    stderr = (CACHE / path).with_suffix(".stderr").read_text()
    expected = Counter((int(line), int(col), msg, level) for msg, line, col in re.findall(
        r"^error: (unneeded late initialization)\n +--> tests/" +
        re.escape(path) + r":(\d+):(\d+)", stderr, re.M))
    if expected.total() != 25:
        raise ValueError(expected)
    rows = [r for r in report["diagnostics"] if r["code"] == LINT and r["path"] == path]
    require("pinned declarations and groups", expected, Counter(
        (r["line"], r["column"], r["message"], r["severity"]) for r in rows))
    if any(row.get("suggestions") for row in rows):
        raise ValueError("unexpected late initialization rewrite")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        folder = Path(temp).resolve()
        root = package(folder)
        changed = SOURCE.replace("let allowed; // hit", "let allowed;").replace(
            "Vec::<u32>::new()", "Guard")
        edits(root, verify(folder, root, SOURCE), verify(folder, root, changed), clippy=True)
