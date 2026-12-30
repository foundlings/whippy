"""Compare bounded range index diagnostics with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::needless_range_loop"
SOURCE = """#![warn(clippy::needless_range_loop)]
#![allow(dead_code)]

struct Custom([u8; 4]);

impl std::ops::Index<usize> for Custom {
    type Output = u8;
    fn index(&self, index: usize) -> &u8 { &self.0[index] }
}

fn main() {
    let array = [10, 20, 30, 40];
    let mut values = vec![1, 2, 3, 4];
    for index in 1..3 { // loop
        println!("{}", array[index]);
    }
    let offset = 1;
    for index in offset..=offset + 1 { // loop
        values[index] += 1;
    }
    for index in 1..3 {
        println!("{}", array[index % 2]);
    }
    for index in 1..3 {
        println!("{}", array[index] + values[index]);
    }
    for index in 0..values.len() - 1 {
        values[index] += 1;
    }
    for index in 1..3 {
        let inner = [2, 4, 6, 8];
        println!("{}", inner[index]);
    }
    for index in 1..3 {
        println!("{} {:?}", array[index], array);
    }
    let mut destination = [0; 4];
    let mut counter = 0;
    for index in 1..3 {
        destination[index] = array[counter];
        counter += 1;
    }
    let mut swaps = [0, 1, 2, 3];
    let mut counter = 0;
    for index in 0..2 {
        let temporary = swaps[counter];
        swaps[counter] = swaps[index];
        swaps[index] = temporary;
        counter += 2;
    }
    let custom = Custom([1, 2, 3, 4]);
    for index in 1..3 {
        println!("{}", custom[index]);
    }
}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    actual = Counter(site.line for site in locations(expected).elements())
    marked = Counter(number for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// loop"))
    require("pinned bounded loop lines", marked, actual)
    return expected


def main():
    edited = SOURCE.replace('for index in 1..3 { // loop\n        println!("{}", array[index]);',
                            'for index in 1..3 {\n        println!("{}", array[index % 2]);')
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed = expected_at(reference, edited)
        original = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        replacement = check(root, edited, {LINT}, changed, messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, replacement), clippy=True)


if __name__ == "__main__":
    main()
