"""Compare standard copies before split with the pinned Clippy driver."""
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

NAMES = {"clippy::unnecessary_to_owned"}
SOURCE = """#![allow(dead_code)]
#![warn(clippy::unnecessary_to_owned)]
fn standard(text: &str, values: [u8; 3]) {
    let _ = text.to_owned().split('x').count();
    let _ = text.to_string().split("xy").count();
    let _ = values.to_owned().split(|value| *value == 1).count();
    let _ = values.to_vec().split(|value| *value == 2).count();
}
struct Custom;
impl Custom {
    fn to_owned(&self) -> Self { Self }
    fn split(&self, _: char) -> usize { 0 }
}
fn negative(text: &str) -> String {
    let _ = Custom.to_owned().split('x');
    text.to_string()
}
fn main() {}
"""
EDITED = SOURCE.replace("text.to_owned().split", "text.split")
EDITED = EDITED.replace("    let _ = values.to_owned()", "    // Shift the array sites.\n    let _ = values.to_owned()")


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        root = package(Path(directory))
        expected = driver(root.parent, SOURCE, NAMES)
        changed = driver(root.parent, EDITED, NAMES)
        require("four standard ownership copies", 4, locations(expected).total())
        require("three retained copies after edit", 3, locations(changed).total())
        for clippy in (False, True):
            original = check(root, SOURCE, NAMES, expected, messages=True, clippy=clippy)
            edited = check(root, EDITED, NAMES, changed, messages=True, clippy=clippy)
            edits(root, (SOURCE, original), (EDITED, edited), clippy=clippy)
    print("standard copies before split, quiet negatives and served reversal matched")


if __name__ == "__main__":
    main()
