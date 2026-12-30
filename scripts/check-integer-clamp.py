"""Compare integer clamp diagnostics and served operand edits."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::manual_clamp"
SOURCE = """#![warn(clippy::manual_clamp)]
#![allow(dead_code, unused_assignments)]
fn examples(mut x: i32, mut y: i32, mut u: u32) {
    let _ = match x { a if a < 2 => 2, b if b > 9 => 9, c => c }; // lint
    let _ = match x { a if 9 < a => 9, b if 2 > b => 2, c => c }; // lint
    let _ = match x { a if a < 2 => 2, b if b > 9 => 9, _ => y };
    let _ = match x { a if y < 2 => 2, b if b > 9 => 9, c => c };
    if x < 2 { x = 2; } else if x > 9 { x = 9; } // lint
    if x < 2 { x = 3; } else if x > 9 { x = 9; }
    if x < 9 { x = 9; } else if x > 2 { x = 2; }
    if x == 0 { x = 1; } else if x > 9 { x = 9; }
    if u == 0 { u = 5; } else if u > 9 { u = 9; }
    if 0 == u { u = 1; } else if u > 9 { u = 9; } // lint
    let _ = if u == 0 { 1 } else if u > 9 { 9 } else { u }; // lint
    { if x < 2 { x = 2; } if x > 9 { y = 9; } }
    { if x < 2 { x = 2; } let _ = y; if x > 9 { x = 9; } }
    if 9 < x { x = 9; } // lint
    if 2 > x { x = 2; }
}
fn main() {}
"""


def verify(reference, root, source):
    expected = driver(reference, source, {LINT})
    marked = Counter(i for i, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// lint"))
    require("clamp sites", marked, Counter(s.line for s in locations(expected).elements()))
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
    for row in report["diagnostics"]:
        if row["code"] == LINT and (row.get("fix") or row.get("suggestions")):
            raise ValueError(row)
    return source, report


def main():
    edited = SOURCE.replace("x = 9; } // lint", "x = 8; }", 1)
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        reference = Path(directory).resolve()
        root = package(reference)
        edits(root, verify(reference, root, SOURCE), verify(reference, root, edited), clippy=True)


if __name__ == "__main__":
    main()
