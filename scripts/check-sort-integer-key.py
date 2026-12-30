"""Compare owned sort keys with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::unnecessary_sort_by"
SOURCE = """#![warn(clippy::unnecessary_sort_by)]
#![allow(dead_code)]

use std::cmp::Ordering;

struct Record(i32);

impl Record {
    fn cmp(&self, other: &Self) -> Ordering { self.0.cmp(&other.0) }
}

struct Buffer;

impl Buffer {
    fn sort_by(&mut self, _: impl Fn(&i32, &i32) -> Ordering) {}
}

fn key(x: i32) -> i32 { x * 3 }

struct Row { key: i32, other: i32, label: String }

impl Row {
    fn owned(&self) -> String { self.label.clone() }
    fn borrowed(&self) -> &str { &self.label }
}

struct Pair { first: i32, second: i32 }
struct Wrap(i32);

fn main() {
    let mut tuples: Vec<(i32, &str)> = Vec::new();
    tuples.sort_by(|(_, a), (_, b)| a.cmp(b)); // lint
    let mut named: Vec<Pair> = Vec::new();
    named.sort_by(|Pair { first: a, second: _ }, Pair { first: b, second: _ }| a.cmp(b)); // lint
    named.sort_by(|Pair { first: a, second: _ }, Pair { second: b, first: _ }| a.cmp(b));
    let mut wrapped: Vec<Wrap> = Vec::new();
    wrapped.sort_unstable_by(|Wrap(a), Wrap(b)| a.cmp(b)); // lint
    wrapped.sort_by(|&Wrap(a), &Wrap(b)| a.cmp(&b)); // lint
    let mut refs: Vec<&i32> = Vec::new();
    refs.sort_by(|&&a, &&b| a.cmp(&b)); // lint
    let mut arrays: Vec<[i32; 2]> = Vec::new();
    arrays.sort_by(|[a, _], [b, _]| a.cmp(b)); // lint
    arrays.sort_by(|[a, c], [b, d]| (a + c).cmp(&(b + d))); // lint
    arrays.sort_by(|[a, c], [b, d]| (a - c).cmp(&(d - b)));
    let mut labels: Vec<(String,)> = Vec::new();
    labels.sort_by(|(a,), (b,)| a.cmp(b));
    let mut custom: Vec<(Record,)> = Vec::new();
    custom.sort_by(|(a,), (b,)| a.cmp(b));
    let mut rows: Vec<Row> = Vec::new();
    rows.sort_by(|a, b| a.key.cmp(&b.key)); // lint
    rows.sort_by(|a, b| a.key.cmp(&b.other));
    rows.sort_unstable_by(|a, b| b.owned().cmp(&a.owned())); // lint
    rows.sort_by(|a, b| a.label.clone().cmp(&b.label.clone())); // lint
    rows.sort_by(|a, b| a.label.cmp(&b.label));
    rows.sort_by(|a, b| a.borrowed().cmp(b.borrowed()));
    let mut pairs: Vec<(i32, i32)> = Vec::new();
    pairs.sort_by(|a, b| a.0.cmp(&b.0)); // lint
    pairs.sort_by(|a, b| a.0.cmp(&b.1));
    let mut values = vec![4i32, 2, 7];
    values.sort_unstable_by(|left, right| left.cmp(right)); // lint
    values.sort_by(|left, right| (left + 2).abs().cmp(&(right + 2).abs())); // lint
    values.sort_unstable_by(|left, right| key(-right).cmp(&key(-left))); // lint
    values.sort_by(|left, right| (left - right).cmp(&(right - left)));
    let mut refs = vec![&&4i32, &&2, &&7];
    refs.sort_by(|left, right| (***left).abs().cmp(&(***right).abs())); // lint
    refs.sort_by(|left, right| right.cmp(left));
    let mut records = vec![Record(1), Record(2)];
    records.sort_by(|left, right| left.cmp(right));
    Buffer.sort_by(|left, right| (left + 2).cmp(&(right + 2)));
}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter(number for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// lint"))
    require("pinned owned sort key sites", marked,
            Counter(site.line for site in locations(expected).elements()))
    return expected


def main():
    edited = SOURCE.replace("(right + 2).abs())); // lint", "(right + 3).abs()));", 1)
    edited = edited.replace("&b.key)); // lint", "&b.other));", 1)
    edited = edited.replace("(b + d))); // lint", "(d + b)));", 1)
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        reference = Path(directory).resolve()
        root = package(reference)
        original = check(root, SOURCE, {LINT}, expected_at(reference, SOURCE),
                         messages=True, clippy=True)
        changed = check(root, edited, {LINT}, expected_at(reference, edited),
                        messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, changed), clippy=True)


if __name__ == "__main__":
    main()
