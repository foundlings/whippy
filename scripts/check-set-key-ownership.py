"""Compare unnecessary HashSet key allocations with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::unnecessary_to_owned"
SOURCE = """#![warn(clippy::unnecessary_to_owned)]
#![allow(dead_code)]
use std::collections::HashSet;

struct Custom;
impl Custom {
    fn remove(&mut self, _: &String) {}
}

fn scan(key: &[&str], mut custom: Custom) {
    let mut text = HashSet::from([String::from("first")]);
    text.remove(&"query".to_owned()); // borrow
    text.remove(&"query".to_string()); // borrow
    text.remove("query");
    custom.remove(&"query".to_string());

    let mut vectors = HashSet::from([vec!["first"]]);
    vectors.remove(&key.to_vec()); // borrow
    vectors.remove(&["query"].to_vec()); // borrow
    vectors.remove(&(&["query"]).to_vec()); // borrow
    vectors.remove(&["query"].to_vec().clone());
    vectors.remove(["query"].as_slice());
}
fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter((number, line.index("(&") + 2)
                     for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// borrow"))
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line, site.column] += count
    require("pinned HashSet owned key sites", marked, actual)
    return expected


def main():
    edited = SOURCE.replace('text.remove(&"query".to_owned()); // borrow',
                            'text.remove("query");')
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed = expected_at(reference, edited)
        original = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        replacement = check(root, edited, {LINT}, changed, messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, replacement), clippy=True)
    print("Pinned HashSet owned key diagnostics and served reversal matched.")


if __name__ == "__main__":
    main()
