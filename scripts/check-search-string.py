"""Compare standard string find predicates with pinned Clippy."""
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

NAMES = {"clippy::search_is_some"}
SOURCE = """#![allow(dead_code)]
#![warn(clippy::search_is_some)]
fn positive(owned: String, pattern: String, borrowed: &str) {
    let _ = borrowed.find(&pattern).is_some();
    let _ = owned.find(borrowed).is_none();
    let _ = owned[1..].find(&pattern[1..]).is_some();
    let _ = borrowed.find(&pattern[1..]).is_none();
    let _ = owned.find(borrowed).is_some();
    let _ = owned[1..].find(&pattern).is_none();
}
struct Custom;
impl Custom { fn find(self, _: &str) -> Option<usize> { None } }
fn negative(text: &str) {
    let _ = Custom.find("needle").is_none();
    let _ = text.find('n').is_some();
    let _ = text.find(['n', 'e']).is_none();
    let _ = text.find(|value: char| value.is_numeric()).is_some();
}
fn main() {}
"""
EDITED = SOURCE.replace('    let _ = borrowed.find(&pattern).is_some();',
                        '    let _ = borrowed.find(\'a\').is_some();\n    // Shift the remaining sites.')


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        root = package(Path(directory))
        expected = driver(root.parent, SOURCE, NAMES)
        changed = driver(root.parent, EDITED, NAMES)
        require("six standard string predicates", 6, locations(expected).total())
        require("five shifted predicates", 5, locations(changed).total())
        for clippy in (False, True):
            base = check(root, SOURCE, NAMES, expected, messages=True, clippy=clippy)
            edit = check(root, EDITED, NAMES, changed, messages=True, clippy=clippy)
            edits(root, (SOURCE, base), (EDITED, edit), clippy=clippy)
    print("standard string search predicates, typed negatives and served reversal matched")


if __name__ == "__main__":
    main()
