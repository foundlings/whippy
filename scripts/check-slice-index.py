"""Compare written slice-index assertions and exact served edits to pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from clippy_tree import CACHE
from project_edits import scan_groups
from rule_controls import Finding, edits as served_edits, check, driver, locations, package, require

LINT = "clippy::missing_asserts_for_indexing"
NAMES = {LINT}
PINNED = CACHE / "ui/missing_asserts_for_indexing.rs"

AUTHORED = r'''#![allow(dead_code, unused_variables)]
#![warn(clippy::missing_asserts_for_indexing)]
fn less(v: &[u8]) { assert!(v.len() < 5); let _ = v[0] + v[1] + v[2] + v[3] + v[4]; }
fn at_most(v: &[u8]) { assert!(v.len() <= 5); let _ = v[0] + v[1] + v[2] + v[3] + v[4]; }
fn low(v: &[u8]) { assert!(v.len() > 3); let _ = v[0] + v[1] + v[2] + v[3] + v[4]; }
fn reversed(v: &[u8]) { assert!(4 >= v.len()); let _ = v[0] + v[1] + v[2] + v[3] + v[4]; }
fn end_exclusive(v: &[u8]) { assert!(v.len() >= 3); let _ = v[0]; let _ = v[1..4]; }
fn end_inclusive(v: &[u8]) { assert!(v.len() >= 4); let _ = v[0]; let _ = v[1..=4]; }
fn two(a: &[u8], b: &[u8]) {
    assert!(a.len() >= 12); assert!(b.len() >= 15);
    let _ = a[0] + a[12]; let _ = b[5] + b[15];
}
fn eq(a: &[u8], b: &[u8], c: &[u8], d: &[u8]) {
    assert_eq!(a.len(), 2); assert_eq!(b.len(), 4);
    assert_eq!(2, c.len()); assert_eq!(4, d.len());
    let _ = a[0] + a[1] + a[2]; let _ = b[0] + b[1] + b[2];
    let _ = c[0] + c[1] + c[2]; let _ = d[0] + d[1] + d[2];
}
fn debug(a: &[i32], b: &[i32]) {
    assert_eq!(a.len(), 2); debug_assert_eq!(b.len(), 2);
    let _ = a[0] + a[1] + a[2]; let _ = b[0] + b[1] + b[2];
}
fn main() {}
'''

NEGATIVE = r'''#![allow(dead_code, unused_variables)]
#![warn(clippy::missing_asserts_for_indexing)]
fn sufficient(v: &[u8]) { assert!(5 <= v.len()); let _ = v[0] + v[4]; }
fn highest_first(v: &[u8]) { assert!(v.len() >= 4); let _ = v[4] + v[3]; }
fn repeated(v: &[u8]) { assert!(v.len() >= 4); let _ = v[4] + v[4]; }
fn single(v: &[u8]) { assert!(v.len() >= 4); let _ = v[4]; }
fn array(v: &[u8; 5]) { assert!(v.len() >= 4); let _ = v[0] + v[4]; }
fn shadow(v: &[u8], other: &[u8]) { assert!(v.len() >= 4); let _ = v[0]; let v = other; let _ = v[4]; }
fn separate(v: &[u8], other: &[u8]) { assert!(v.len() >= 4); let _ = v[0] + other[4]; }
fn computed(v: &[u8], n: usize) { let _ = v[0] + v[n]; }
fn main() {}
'''


def reference(folder, source, expected_count):
    ordered = Counter()
    edits = Counter()
    expected = driver(folder, source, NAMES, paired_primary=(LINT, Counter()),
                      companion_count={1, 2, 4}, ordered_ranges=ordered, suggestions=edits)
    require("diagnostic count", expected_count, locations(expected).total())
    require("primary span order", locations(expected), Counter(site for site, _ in ordered.elements()))
    require("one machine-applicable assertion edit per finding", expected_count, edits.total())
    for _, group in edits:
        require("edit applicability", ("MachineApplicable",), tuple(part[-1] for part in group))
    return expected, ordered, edits


def compare(root, source, oracle, clippy):
    expected, ordered, edits = oracle
    report = check(root, source, NAMES, expected, messages=True, clippy=clippy)
    actual_ranges = Counter(
        (Finding(LINT, row["path"], row["line"], row["column"], row["severity"]),
         tuple((s["path"], s["line"], s["column"], s["end_line"], s["end_column"])
               for s in row["primary_spans"]))
        for row in report["diagnostics"] if row["code"] == LINT
    )
    require("ordered primary spans and severity", ordered, actual_ranges)
    actual_edits = Counter(
        (Finding(LINT, row["path"], row["line"], row["column"], row["severity"]), group)
        for row in report["diagnostics"] if row["code"] == LINT
        for group in scan_groups(row, lambda path: path)
    )
    require("exact replacement text, range and applicability", edits, actual_edits)
    return report


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        pinned_source = PINNED.read_text()
        pinned = reference(folder, pinned_source, 15)
        authored = reference(folder, AUTHORED, 12)
        negative = reference(folder, NEGATIVE, 0)
        lines = AUTHORED.splitlines(keepends=True)
        for _, ((path, start, end, replacement, _),) in sorted(authored[2].elements(), reverse=True,
                                                               key=lambda item: item[1][0][1]):
            require("single-line local edit", ("main.rs", start[0]), (path, end[0]))
            line = lines[start[0] - 1]
            lines[start[0] - 1] = line[:start[1] - 1] + replacement + line[end[1] - 1:]
        fixed = "".join(lines)
        corrected = reference(folder, fixed, 0)
        for clippy in (False, True):
            compare(root, pinned_source, pinned, clippy)
            compare(root, NEGATIVE, negative, clippy)
            original = compare(root, AUTHORED, authored, clippy)
            clean = compare(root, fixed, corrected, clippy)
            served_edits(root, (AUTHORED, original), (fixed, clean), clippy=clippy)


if __name__ == "__main__":
    main()
