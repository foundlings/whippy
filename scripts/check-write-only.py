"""Compare simple write-only standard collections with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding
from rule_controls import check, driver, package, require


NAMES = {"clippy::collection_is_never_read"}
POSITIVE_LINES = (*range(5, 18), 29)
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
    let mut string = String::new(); string.push_str("x");
    let mut deque = VecDeque::new(); deque.push_front(1);
    let mut cleared = Vec::<i32>::new(); cleared.clear();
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
    let mut shadow = Vec::<i32>::new(); shadow.push(1); let shadow = vec![2]; let _ = shadow.len();
}
fn consume(_: &[i32]) {}
struct Custom;
impl Custom { fn push(&mut self, _: i32) {} }
fn main() {}
"""


def expected_sites(text):
    expected = Counter()
    for line in POSITIVE_LINES:
        start = text.splitlines()[line - 1].index("let ") + 1
        expected[Finding("clippy::collection_is_never_read", "main.rs", line, start, "warning")] += 1
    return expected


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        expected = expected_sites(SOURCE)
        pinned = driver(folder, SOURCE, NAMES)
        pinned_expected = expected.copy()
        pinned_expected[Finding("clippy::collection_is_never_read", "main.rs", 27, 5, "warning")] += 1
        require("pinned positive and closure controls", pinned_expected, pinned)
        check(root, SOURCE, NAMES, expected, messages=True, clippy=True)


if __name__ == "__main__":
    main()
