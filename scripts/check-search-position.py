"""Compare written iterator position predicates with the pinned Clippy driver."""
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

NAMES = {"clippy::search_is_some"}
SOURCE = """#![allow(dead_code)]
#![warn(clippy::search_is_some)]
fn positive(values: &[u8]) -> (bool, bool, bool, bool) {
    let first = values.iter().position(|value| *value == 5).is_some();
    let no_first = values.iter().position(|value| *value == 6).is_none();
    let last = values.iter().rposition(|value| *value == 7).is_some();
    let no_last = values.iter().rposition(|value| *value == 8).is_none();
    (first, no_first, last, no_last)
}
struct Custom;
struct Flag;
impl Flag { fn is_some(self) -> bool { true } }
impl Custom {
    fn position(self, _: impl Fn(u8) -> bool) -> Option<usize> { Some(0) }
    fn rposition(self, _: impl Fn(u8) -> bool) -> Flag { Flag }
}
fn negative() {
    let _ = Custom.position(|value| value != 0).is_none();
    let _ = Custom.rposition(|value| value != 0).is_some();
}
fn main() {}
"""
EDITED = SOURCE.replace(".position(|value| *value == 6).is_none()", ".any(|value| *value == 6)")
EDITED = EDITED.replace("    let last", "    // Shift the remaining primary locations.\n    let last")


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        root = package(Path(directory))
        expected = driver(root.parent, SOURCE, NAMES)
        edited_expected = driver(root.parent, EDITED, NAMES)
        require("four original diagnostics", 4, locations(expected).total())
        require("three edited diagnostics", 3, locations(edited_expected).total())
        for clippy in (False, True):
            original = check(root, SOURCE, NAMES, expected, clippy=clippy)
            changed = check(root, EDITED, NAMES, edited_expected, clippy=clippy)
            edits(root, (SOURCE, original), (EDITED, changed), clippy=clippy)
    print("four iterator position predicates, custom negatives and served reversals matched")


if __name__ == "__main__":
    main()
