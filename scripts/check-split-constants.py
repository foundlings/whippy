"""Compare constant split limits and served reversals with pinned Clippy."""
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

NAMES = {"clippy::suspicious_splitn"}
SOURCE = """#![allow(dead_code)]
#![warn(clippy::suspicious_splitn)]
fn standard(text: &str) {
    const ZERO: usize = 0;
    let _ = text.splitn(ZERO + 1, ',');
    let _ = text.rsplitn(ZERO, ',');
    const TWO: usize = 2;
    let _ = text.splitn(TWO, ',');
    let bound = 0usize;
    let _ = text.splitn(bound, ',');
    let _ = "".splitn(ZERO, ',');
    {
        const ZERO: usize = 2;
        let _ = text.splitn(ZERO, ',');
    }
}
struct Custom;
impl Custom {
    fn splitn(&self, _: usize, _: char) {}
}
fn negative() {
    const ZERO: usize = 0;
    let _ = Custom.splitn(ZERO, ',');
}
#[allow(clippy::suspicious_splitn)]
fn allowed(text: &str) {
    const ZERO: usize = 0;
    let _ = text.splitn(ZERO, ',');
}
fn main() {}
"""
EDITED = SOURCE.replace("text.splitn(ZERO + 1", "text.splitn(TWO", 1)


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        root = package(Path(directory))
        expected = driver(root.parent, SOURCE, NAMES)
        changed = driver(root.parent, EDITED, NAMES)
        require("two standard constant split limits", 2, locations(expected).total())
        require("one unchanged zero split remains", 1, locations(changed).total())
        for clippy in (False, True):
            original = check(root, SOURCE, NAMES, expected, messages=True, clippy=clippy)
            edited = check(root, EDITED, NAMES, changed, messages=True, clippy=clippy)
            edits(root, (SOURCE, original), (EDITED, edited), clippy=clippy)
    print("standard constant split limits, negatives and served reversal matched")


if __name__ == "__main__":
    main()
