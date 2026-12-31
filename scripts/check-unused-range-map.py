"""Compare direct literal range map controls with both pinned profiles and served edits."""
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
    let _ = (start()..4).map(|_| 9);           // variable bound
    let _ = (end()..8).map(|_| 9);             // generated bound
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
DEFAULT_SOURCE = "fn main() { let _ = (0..4).map(|_| 9); }\n"
EDIT = SOURCE.replace("(0..4).map(|_| 9);                 // eligible half-open",
                       "(0..4).map(|index| index);         // used parameter")


def sites(reference):
    return locations(reference)


def verify(root, text, oracle, profile):
    return check(root, text, NAMES, oracle, messages=True, clippy=profile)


def main():
    with TemporaryDirectory(prefix="whippy-unused-range-map-") as temporary:
        folder = Path(temporary)
        root = package(folder)
        for profile in (False, True):
            default_reference = driver(folder, DEFAULT_SOURCE, NAMES)
            if locations(default_reference):
                raise ValueError(("pinned default allow control", profile, default_reference))
            default_report = check(root, DEFAULT_SOURCE, NAMES, default_reference,
                                   messages=True, clippy=profile)
            if any(item["code"] == LINT for item in default_report["diagnostics"]):
                raise ValueError(("default allow finding", profile, default_report))
            original = driver(folder, SOURCE, NAMES)
            changed = driver(folder, EDIT, NAMES)
            expected = sites(original)
            if expected.total() != 8:
                raise ValueError(("pinned original control count", profile, expected))
            edited_expected = sites(changed)
            if edited_expected.total() != 7:
                raise ValueError(("pinned edited control count", profile, edited_expected))
            initial = verify(root, SOURCE, original, profile)
            revised = verify(root, EDIT, changed, profile)
            compare_served(
                Path("target/release/whippy").resolve(), root,
                folder / f"cache-{profile}", root / "main.rs",
                [(SOURCE, initial), (EDIT, revised), (SOURCE, initial)], clippy=profile,
            )
        print("unused range map controls matched both profiles and served reversal")


if __name__ == "__main__":
    main()
