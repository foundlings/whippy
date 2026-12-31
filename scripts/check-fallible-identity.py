"""Compare fallible identity controls and target edits with pinned Clippy."""
from pathlib import Path
import tempfile

from collections import Counter

from rule_controls import Finding, check, driver, edits, locations, package, require

SOURCE = Path("corpus/clippy/ui/useless_conversion_try.rs")
LINT = "clippy::useless_conversion"
NAMES = [LINT]
EDIT = '''
fn edit_target(value: i64) -> i64 {
    value.try_into().unwrap()
}
'''
ADDITIONAL = '''
fn inferred_identity() {
    let _: String = String::new().try_into().unwrap();
}
'''
UNRESOLVED = '''
#![deny(clippy::useless_conversion)]
use std::convert::TryInto;
fn unresolved<T, U>(value: T) -> Result<U, <T as TryInto<U>>::Error>
where
    T: TryInto<U>,
{
    value.try_into()
}
fn main() {}
'''

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    text = SOURCE.read_text()
    original = text + EDIT + ADDITIONAL
    expected = driver(folder, original, NAMES)
    pinned = Counter(
        Finding(LINT, "main.rs", line, column, "error")
        for line, column in (
            (7, 13), (9, 5), (18, 13), (20, 21), (22, 21),
            (26, 21), (28, 11), (84, 5), (88, 21),
        )
    )
    require("pinned fallible identity sites and deny levels", pinned,
            locations(expected))
    require("pinned control count", 9, sum(pinned.values()))

    warned = original.replace("#![deny(clippy::useless_conversion)]",
                              "#![warn(clippy::useless_conversion)]", 1)
    warned_expected = driver(folder, warned, NAMES)
    warned_sites = Counter(
        Finding(LINT, "main.rs", line, column, "warning")
        for line, column in (
            (7, 13), (9, 5), (18, 13), (20, 21), (22, 21),
            (26, 21), (28, 11), (84, 5), (88, 21),
        )
    )
    require("pinned fallible identity warning sites and levels", warned_sites,
            locations(warned_expected))

    for clippy in (False, True):
        report = check(root, original, NAMES, expected, clippy=clippy)
        check(root, warned, NAMES, warned_expected, clippy=clippy)

        unresolved_expected = driver(folder, UNRESOLVED, NAMES)
        require("unresolved generic conversion stays silent", Counter(),
                locations(unresolved_expected))
        unresolved_report = check(root, UNRESOLVED, NAMES, unresolved_expected,
                                  clippy=clippy)

        changed = original.replace("fn edit_target(value: i64) -> i64 {",
                                   "fn edit_target(value: i64) -> i32 {")
        changed_expected = driver(folder, changed, NAMES)
        if changed_expected == expected:
            raise ValueError("changing the target type did not change pinned findings")
        changed_report = check(root, changed, NAMES, changed_expected, clippy=clippy)
        edits(root, (original, report), (changed, changed_report), clippy=clippy)

    print("fallible identity controls, deny level, and target reversal matched")
