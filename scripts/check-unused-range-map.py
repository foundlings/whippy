"""Compare direct literal range map controls with both pinned profiles and served edits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from rule_controls import check, driver, locations, package

LINT = "clippy::map_with_unused_argument_over_ranges"
NAMES = {LINT}
SOURCE = """\
#![allow(dead_code, unused_variables, unused_must_use)]
#![warn(clippy::map_with_unused_argument_over_ranges)]
fn main() {
    let _ = (0..4).map(|_| 9);                 // eligible half-open
    let _ = (2..=5).map(|_| 9);                // eligible inclusive
    let _ = (0..4).map(|_| { 9 });             // eligible block
    let _ = (1..3).map(|_| 9).collect::<Vec<_>>(); // eligible collect
    let _ = (0..=2).map(|_| { 9 }).collect::<Vec<_>>(); // eligible chained block
    let _ = (3..7).map(|_| 2);                 // eligible second literal
    let _ = (4..=5).map(|_| 3);                // eligible second inclusive
    let _ = (0..4).map(|index| index);         // used parameter
    let _ = (start..4).map(|_| 9);             // variable bound
    let _ = (0..end()).map(|_| 9);             // generated bound
    let _ = (0..).map(|_| 9);                  // open range
    let _ = [0, 1, 2].into_iter().map(|_| 9);  // non-range iterator
    let _ = (0..4).map(|value| value);         // named and used
}
#[allow(clippy::map_with_unused_argument_over_ranges)]
fn allowed() { let _ = (0..3).map(|_| 1); }
#[deny(clippy::map_with_unused_argument_over_ranges)]
fn denied() { let _ = (0..3).map(|_| 1); }
fn start() -> usize { 0 }
fn end() -> usize { 4 }
"""
EDIT = SOURCE.replace("(0..4).map(|_| 9);                 // eligible half-open",
                       "(0..5).map(|_| 9);                 // eligible half-open")


def sites(reference):
    return locations(reference)


def verify(folder, text, oracle):
    report = check(package(folder), text, NAMES, oracle, messages=True, clippy=True)
    actual = Counter((item["code"], item["line"], item["column"], item["severity"])
                     for item in report["diagnostics"] if item["code"] == LINT)
    expected = Counter((site.lint, site.line, site.column, site.level)
                       for site in locations(oracle).elements())
    if actual != expected:
        raise ValueError(("unused range map findings", expected, actual))
    return report


def main():
    with TemporaryDirectory(prefix="whippy-unused-range-map-") as temporary:
        folder = Path(temporary)
        for profile in (False, True):
            original = driver(folder, SOURCE, NAMES, clippy=profile)
            changed = driver(folder, EDIT, NAMES, clippy=profile)
            expected = sites(original)
            if expected.total() != 7:
                raise ValueError(("pinned original control count", profile, expected))
            root = package(folder)
            initial = verify(root, SOURCE, original)
            revised = verify(root, EDIT, changed)
            compare_served(
                Path("target/release/whippy").resolve(), root,
                folder / f"cache-{profile}", root / "main.rs",
                [(SOURCE, initial), (EDIT, revised), (SOURCE, initial)], clippy=profile,
            )
        print("unused range map controls matched both profiles and served reversal")


if __name__ == "__main__":
    main()
