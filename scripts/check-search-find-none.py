"""Compare Iterator find predicates and custom negatives with pinned Clippy."""
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

NAMES = {"clippy::search_is_some"}
SOURCE = """#![allow(dead_code)]
#![warn(clippy::search_is_some)]
fn positive(values: &[u8]) -> (bool, bool) {
    let found = values.iter().find(|value| **value == 1).is_some();
    let missing = values.iter().find(|value| **value == 2).is_none();
    (found, missing)
}
struct Custom;
struct Flag;
impl Flag { fn is_none(self) -> bool { false } }
impl Custom {
    fn find(self, _: impl Fn(u8) -> bool) -> Option<u8> { Some(0) }
    fn seek(self, _: impl Fn(u8) -> bool) -> Flag { Flag }
}
fn negative() {
    let _ = Custom.find(|value| value != 0).is_none();
    let _ = Custom.seek(|value| value != 0).is_none();
}
fn main() {}
"""
EDITED = SOURCE.replace("    let missing", "    // Shift the missing predicate.\n    let missing")
EDITED = EDITED.replace(".find(|value| **value == 1).is_some()", ".any(|value| *value == 1)")


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        root = package(Path(directory))
        expected = driver(root.parent, SOURCE, NAMES)
        edited = driver(root.parent, EDITED, NAMES)
        require("two original diagnostics", 2, locations(expected).total())
        require("one shifted diagnostic", 1, locations(edited).total())
        for clippy in (False, True):
            original = check(root, SOURCE, NAMES, expected, clippy=clippy)
            changed = check(root, EDITED, NAMES, edited, clippy=clippy)
            edits(root, (SOURCE, original), (EDITED, changed), clippy=clippy)
    print("Iterator find predicates, custom negatives and served reversal matched")


if __name__ == "__main__":
    main()
