"""Compare temporary UTF-8 allocations with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::unnecessary_to_owned"
SOURCE = """#![warn(clippy::unnecessary_to_owned)]
#![allow(dead_code)]

struct Custom;
impl Custom {
    fn from_utf8(input: Vec<u8>) -> Result<String, std::string::FromUtf8Error> {
        String::from_utf8(input)
    }
}
fn inspect(data: &[u8]) {
    let _: &str = &String::from_utf8(data.to_vec()).expect("encoded text"); // borrow
    let _: &str = &String::from_utf8(b"text".to_vec()).unwrap(); // borrow
    let _: &str = &String::from_utf8(b"note".as_slice().to_owned()).unwrap(); // borrow
    let _: &String = &String::from_utf8(data.to_vec()).unwrap();
    let _: String = String::from_utf8(data.to_vec()).unwrap();
    let _: &str = &Custom::from_utf8(data.to_vec()).unwrap();
}
fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter((number, line.index("= &") + 3)
                     for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// borrow"))
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line, site.column] += count
    require("pinned temporary UTF-8 allocation sites", marked, actual)
    return expected


def main():
    edited = SOURCE.replace(
        'let _: &str = &String::from_utf8(data.to_vec()).expect("encoded text"); // borrow',
        'let _: &String = &String::from_utf8(data.to_vec()).expect("encoded text");',
    )
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed = expected_at(reference, edited)
        original = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        replacement = check(root, edited, {LINT}, changed, messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, replacement), clippy=True)
    print("Pinned temporary UTF-8 allocation diagnostics and served reversal matched.")


if __name__ == "__main__":
    main()
