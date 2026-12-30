"""Compare adjacent equivalent branches with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import re
import tempfile

from clippy_tree import CACHE
from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::if_same_then_else"
PATHS = ("ui/if_same_then_else.rs", "ui/if_same_then_else2.rs")
SOURCE = """#![warn(clippy::if_same_then_else)]
#![allow(unused)]
fn generic<T: Copy + PartialOrd + std::ops::Add<Output=T>>(p: bool, a: T, b: T) {
    _ = if p { a == b } else { b == a }; // hit
    _ = if p { a <= b } else { b >= a }; // hit
    _ = if p { a + b } else { b + a };
}
fn pop(a: &mut Vec<u32>) -> u32 { a.pop().unwrap_or_default() }
fn primitive(p: bool, a: u32, b: u32, values: &mut Vec<u32>) {
    _ = if p { a + b } else { b + a }; // hit
    _ = if p { a ^ b } else { b ^ a }; // hit
    _ = if p { a > b } else { b < a }; // hit
    _ = if p { a >> b } else { b >> a };
    _ = if p { a - b } else { b - a };
    _ = if p { a < b } else { b <= a };
    _ = if p { pop(values) + a } else { b + pop(values) };
    _ = if p { /* left */ a == b } else { /* right */ b == a };
}
fn renamed(p: bool, input: &[u32], outer: u32) {
    /* hit */ if p {
        for _ in input { let x = outer; if x == 0 { break; } else { continue; } }
    } else {
        for _ in input { let y = outer; if y == 0 { break; } else { continue; } }
    }
    if p {
        for _ in input { let x = outer; if x == 0 { break; } else { continue; } }
    } else {
        for _ in input { let y = outer; if outer == 0 { break; } else { continue; } }
    }
}
fn main() {}
"""


def verify(folder, root, source):
    fixes = Counter()
    expected = driver(folder, source, {LINT}, suggestions=fixes)
    require("driver markers", Counter(i for i, line in enumerate(source.splitlines(), 1)
                                     if line.endswith("// hit") or "/* hit */" in line),
            Counter(s.line for s in locations(expected).elements()))
    require("driver edits", Counter(), fixes)
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
    if any(row.get("suggestions") for row in report["diagnostics"] if row["code"] == LINT):
        raise ValueError("unexpected branch rewrite")
    return source, report


def pinned(report, level):
    expected = Counter()
    for path in PATHS:
        stderr = (CACHE / path).with_suffix(".stderr").read_text()
        for msg, line, col in re.findall(
                r"^error: (this `if` has identical blocks)\n +--> tests/" +
                re.escape(path) + r":(\d+):(\d+)", stderr, re.M):
            expected[path, int(line), int(col), msg, level] += 1
    if expected.total() != 29:
        raise ValueError(expected)
    rows = [r for r in report["diagnostics"] if r["code"] == LINT and r["path"] in PATHS]
    require("pinned blocks", expected, Counter((r["path"], r["line"], r["column"],
                                               r["message"], r["severity"]) for r in rows))
    if any(row.get("suggestions") for row in rows):
        raise ValueError("unexpected pinned rewrite")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        folder = Path(temp).resolve()
        root = package(folder)
        changed = SOURCE.replace("b ^ a }; // hit", "b | a };")
        edits(root, verify(folder, root, SOURCE), verify(folder, root, changed), clippy=True)
