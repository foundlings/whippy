"""Compare ordered single-use bindings and coercion exclusions with Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from project_edits import scan_groups
from rule_controls import check, driver, edits, package, primary_ranges, require

LINT = 'clippy::tuple_array_conversions'
SOURCE = r'''#![warn(clippy::tuple_array_conversions)]
fn main() {
    let samples = [(11u16, 13u16)];
    let arrays: Vec<[u16; 2]> = samples.iter().map(|&(lo, hi)| [lo, hi]).collect();
    let _: Vec<(u16, u16)> = arrays.iter().map(|&[lo, hi]| (lo, hi)).collect();
    let (left, right) = (String::new(), String::new());
    let _ = [left, right];
    let [low, high] = [3, 4];
    let _ = (high, low);
    let [low, high] = [3, 4];
    let _ = (low, low);
    let (lo, hi) = (1, 2);
    let _ = [lo, hi];
    let _ = lo;
    let (lo, hi) = (1, 2);
    let _ = hi;
    let _ = [lo, hi];
    let (a, b) = (1, 2);
    let (c, d) = (3, 4);
    let _ = [a, d];
    let (head, (second, third)) = (1, (2, 3));
    let _ = [head, third];
    let [first, last] = [9, 11];
    let _ = (first, last);
}
fn weaken(input: [&mut u8; 2]) -> (&u8, &mut u8) {
    let [a, b] = input;
    (a, b)
}
'''


def compare(folder, root, text, lines):
    spans, fixes = Counter(), Counter()
    expected = driver(folder, text, {LINT}, primary_ranges=spans, suggestions=fixes)
    actual = sorted(site.line for site, _ in expected.elements())
    require("independent destructuring lines", lines, actual)
    require("no pinned edits", Counter(), fixes)
    report = check(root, text, {LINT}, expected, messages=True, clippy=True)
    require("full ranges", spans, primary_ranges(report, {LINT}))
    for row in report["diagnostics"]:
        if row["code"] == LINT:
            require("no fixes", [], list(scan_groups(row, lambda path: path)))
    return text, report


def main():
    with TemporaryDirectory(dir="scratch") as folder:
        path = Path(folder).resolve()
        root = package(path)
        before = compare(path, root, SOURCE, [4, 5, 7, 24])
        changed = SOURCE.replace("(first, last)", "(last, first)")
        after = compare(path, root, changed, [4, 5, 7])
        edits(root, before, after, clippy=True)


if __name__ == "__main__":
    main()
