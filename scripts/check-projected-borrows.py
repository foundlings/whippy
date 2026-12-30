"""Compare projected borrow edits and delayed union dereferences."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from project_edits import scan_groups
from rule_controls import BINARY, Finding, check, driver, locations, package, require

LINT = "clippy::deref_addrof"
SOURCE = """#![warn(clippy::deref_addrof)]
#![allow(dangerous_implicit_autorefs)]
use std::mem::ManuallyDrop as Guard;
#[derive(Copy, Clone)]
struct Point { x: i32 }
union Store {
    number: u32,
    point: Guard<Point>,
    pair: (Guard<Point>, u8),
    lanes: [Guard<[u8; 2]>; 2],
}
fn sample(mut s: Store, p: Point) {
    let _ = *&[3; 5]; // hit
    let _ = *&[3, 5];
    let _ = *&p.x; // hit
    unsafe {
        (*&mut s.number) = 8; // hit
        (*&mut s.point).x = 2; // hit
        (*&raw mut s.point).x = 3; // hit
        (*&mut s.lanes[0])[1] = 6; // hit
        (*&mut s.pair).1 = 4; // hit
        (*&mut s.pair).0.x = 1;
        let _ = (*&s.point).x; // hit
    }
}
fn main() {}
"""
EDITED = SOURCE.replace("*&p.x; // hit", "p.x;")


def reference(folder, text, count):
    fixes = Counter()
    expected = driver(folder, text, {LINT}, suggestions=fixes)
    marked = Counter(i for i, line in enumerate(text.splitlines(), 1) if line.endswith("// hit"))
    require("marked count", count, marked.total())
    require("driver anchors", marked, Counter(s.line for s in locations(expected).elements()))
    require("driver fixes", locations(expected), Counter(s for s, _ in fixes.elements()))
    return expected, fixes


def verify(root, text, oracle, clippy):
    expected, fixes = oracle
    report = check(root, text, {LINT}, expected, messages=True, clippy=clippy)
    actual = Counter((Finding(LINT, d["path"], d["line"], d["column"], d["severity"]), group)
                     for d in report["diagnostics"] if d["code"] == LINT
                     for group in scan_groups(d, lambda name: name))
    require("borrow ranges, replacements and applicability", fixes, actual)
    return text, report


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        initial = reference(folder, SOURCE, 8)
        changed = reference(folder, EDITED, 7)
        root = package(folder)
        for clippy in (False, True):
            first = verify(root, SOURCE, initial, clippy)
            second = verify(root, EDITED, changed, clippy)
            compare_served(BINARY, root, folder / f"cache-{clippy}", root / "main.rs",
                           [first, second, first], clippy=clippy)


if __name__ == "__main__":
    main()
