"""Compare simple write-only standard collections with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from project_edits import scan_groups
from rule_controls import check, driver, edits, package, primary_ranges, require


NAMES = {"clippy::collection_is_never_read"}
POSITIVE_LINES = (*range(5, 15), 31)
SOURCE = """#![warn(clippy::collection_is_never_read)]
#![allow(dead_code, unused_variables)]
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, LinkedList, VecDeque};
fn positive() {
    let mut map = HashMap::new(); map.insert(1, 2);
    let mut set = HashSet::new(); set.insert(1);
    let mut tree = BTreeMap::new(); tree.insert(1, 2);
    let mut tree_set = BTreeSet::new(); tree_set.insert(1);
    let mut heap = BinaryHeap::new(); heap.push(1);
    let mut list = LinkedList::new(); list.push_front(1);
    let mut vector = Vec::new(); vector.push(1);
    let mut string = String::new(); string.push('x');
    let mut deque = VecDeque::new(); deque.push_front(1);
    let mut cleared = Vec::<i32>::new(); cleared.clear();
}
fn other_operations() {
    let mut sorted = vec![2, 1]; sorted.sort();
    let mut reversed = vec![1, 2]; reversed.reverse();
    let mut pushed = vec![1]; pushed.push(2);
}
fn negative(mut data: Vec<i32>, mut map: HashMap<i32, i32>) {
    let mut unused = Vec::<i32>::new();
    let mut read_after = Vec::<i32>::new(); read_after.push(1); let _ = read_after.len();
    let mut read_before = Vec::<i32>::new(); let _ = read_before.len(); read_before.push(1);
    let mut borrowed = Vec::<i32>::new(); borrowed.push(1); consume(&borrowed);
    let mut formatted = Vec::<i32>::new(); formatted.push(1); println!("{formatted:?}");
    let mut consumed = HashSet::new(); if consumed.insert(1) { }
    let mut closure_read = Vec::<i32>::new(); closure_read.push(1); let _ = || closure_read.len();
    let mut closure_write = Vec::<i32>::new(); let _ = || closure_write.push(1);
    let mut custom = Custom; custom.push(1);
    let mut shadow = Vec::<i32>::new(); shadow.push(1); let shadow = Vec::<i32>::new(); println!("{shadow:?}");
    let mut extension = Vec::new(); extension.push(1); extension.inspect_count();
}
fn consume(_: &[i32]) {}
trait Inspect { fn inspect_count(&self); }
impl Inspect for Vec<i32> { fn inspect_count(&self) {} }
struct Custom;
impl Custom { fn push(&mut self, _: i32) {} }
fn main() {}
"""


def compare(folder, root, source, lines):
    ranges, suggestions = Counter(), Counter()
    reference = driver(folder, source, NAMES, primary_ranges=ranges, suggestions=suggestions)
    # The driver also covers sort, reverse, vec! and a write inside a closure.
    gaps = {17, 18, 19, 29}
    require("driver sites", Counter((*lines, *gaps)),
            Counter(site.line for site, _ in reference.elements()))
    require("driver edits", Counter(), suggestions)
    expected = Counter({key: n for key, n in reference.items() if key[0].line not in gaps})
    spans = Counter({key: n for key, n in ranges.items() if key[0].line not in gaps})
    report = check(root, source, NAMES, expected, messages=True, clippy=True)
    require("complete primary spans", spans, primary_ranges(report, NAMES))
    require("no edits", [], [group for row in report["diagnostics"] if row["code"] in NAMES
                              for group in scan_groups(row, lambda path: path)])
    return report


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        original = compare(folder, root, SOURCE, POSITIVE_LINES)
        revised = SOURCE.replace("vector.push(1);", "vector.push(1); let _ = vector.len();")
        updated = compare(folder, root, revised, [line for line in POSITIVE_LINES if line != 11])
        edits(root, (SOURCE, original), (revised, updated), clippy=True)


if __name__ == "__main__":
    main()
