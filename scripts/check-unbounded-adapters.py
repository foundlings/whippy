"""Compare unbounded standard iterator adapters and terminals with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::infinite_iter"
NAMES = {LINT}
SOURCE = r'''#![allow(dead_code, unused_must_use)]
#![warn(clippy::infinite_iter)]
use std::collections::HashSet;
use std::iter;

fn positives() {
    let _ = iter::repeat(1).filter_map(Some).count();
    let _ = (0..).zip(0..).count();
    let _ = (0..).by_ref().count();
    let _ = iter::repeat(1).collect::<Vec<_>>();
    let _: HashSet<i32> = (0..).collect();
    let _ = (0..8).chain(0..).max();
    let _ = (0..).flat_map(|value| 0..value).product::<usize>();
    (0..8).rev().cycle().map(|value| value + 1).for_each(|_| {});
    let _ = (0..).filter(|_| true).last();
    let _ = (0..).cycle().max();
}

fn negatives() {
    let _ = (0..).take(3).count();
    let _ = (0..).find(|value| *value == 2);
    let _ = (0..).any(|value| value == 2);
    let _ = (0..).all(|value| value < 2);
    let _ = Custom.iter().count();
    let _ = Custom.iter().collect::<Vec<u8>>();
}

#[allow(clippy::infinite_iter)]
fn locally_allowed() {
    let _ = iter::repeat(1).count();
}

struct Custom;
struct CustomIter;
impl Custom { fn iter(&self) -> CustomIter { CustomIter } }
impl CustomIter {
    fn count(self) -> usize { 0 }
    fn collect<T>(self) -> T where T: Default { T::default() }
}
fn main() {}
'''

EDITED = SOURCE.replace("iter::repeat(1).filter_map(Some).count()", "[1].iter().filter_map(Some).count()", 1)


def main():
    with TemporaryDirectory(prefix="whippy-unbounded-adapters-") as folder:
        directory = Path(folder)
        root = package(directory)
        reports = []
        for source in (SOURCE, EDITED):
            expected = driver(directory, source, NAMES)
            require("pinned positive site count", Counter({"positive": 10 if source is SOURCE else 9}),
                    Counter({"positive": locations(expected).total()}))
            reports.append((source, expected))
        negative_source = r'''#![allow(dead_code, unused_must_use)]
#![warn(clippy::infinite_iter)]
fn controls() {
    let _ = (0..).skip_while(|_| true).count();
    let _ = (0..).zip(0..4).count();
    let _ = (0..).take(3).count();
    let _ = (0..).find(|value| *value == 2);
    let _ = (0..).any(|value| value == 2);
    let _ = (0..).all(|value| value < 2);
    let _ = Custom.iter().count();
    let _ = Custom.iter().collect::<Vec<u8>>();
}
struct Custom;
struct CustomIter;
impl Custom { fn iter(&self) -> CustomIter { CustomIter } }
impl CustomIter {
    fn count(self) -> usize { 0 }
    fn collect<T>(self) -> T where T: Default { T::default() }
}
fn main() {}
'''
        require("pinned bounded, short-circuit and custom negatives", Counter(),
                locations(driver(directory, negative_source, NAMES)))
        for profile in (False, True):
            checked = [(source, check(root, source, NAMES, expected, clippy=profile))
                       for source, expected in reports]
            edits(root, *checked, clippy=profile)
        suppressed = SOURCE.replace("#![warn(clippy::infinite_iter)]", "#![allow(clippy::infinite_iter)]", 1)
        suppressed_driver = driver(directory, suppressed, NAMES)
        require("module-level allow", Counter(), locations(suppressed_driver))
        for profile in (False, True):
            check(root, suppressed, NAMES, suppressed_driver, clippy=profile)
        print("Pinned unbounded adapter controls and served reversals matched in both profiles")


if __name__ == "__main__":
    main()
