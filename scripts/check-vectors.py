#!/usr/bin/env python3
"""Compare vector diagnostics, shadowing, levels, and served edits with the pinned driver."""

from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package
from nagz_differential import Finding, require

SOURCE = r"""#![allow(dead_code, unused_variables)]
fn as_slice(_: &[u16]) {}
fn positives() {
    let mut first = Vec::new();
    first.push(11u16);
    first.push(12);
    let mut reserved: Vec<u16> = Vec::new();
    reserved.reserve(9);
    let mut resized = vec![4u16];
    resized.resize(0, 3);
    let mut zeroed = Vec::<u16>::with_capacity(7);
    zeroed.resize(7, 0);
    let _: Vec<Vec<u16>> = vec![Vec::with_capacity(5); 3];
    let _: Vec<_> = vec![std::rc::Rc::new(7u16); 3];
    as_slice(&vec![7, 8]);
    let mut from = vec![5u16];
    let mut into = vec![8u16];
    into.extend(from.drain(..));
    let _: Vec<_> = into.drain(..).collect();
}

struct LocalVec;
impl LocalVec {
    fn new() -> Self { Self }
    fn push(&mut self, _: u16) {}
    fn reserve(&mut self, _: usize) {}
    fn resize(&mut self, _: usize, _: u16) {}
    fn extend(&mut self, _: impl Iterator<Item=u16>) {}
    fn drain(&mut self, _: std::ops::RangeFull) -> std::iter::Empty<u16> { std::iter::empty() }
    fn with_capacity(_: usize) -> Self { Self }
}

fn negatives(n: usize) {
    #[derive(Clone)] struct Rc;
    impl Rc { fn new(_: u16) -> Self { Self } }
    macro_rules! vec { ($e:expr; $n:expr) => { std::vec![$e; $n] } }
    let mut custom = LocalVec::new();
    custom.push(1);
    let mut custom = LocalVec::new();
    custom.reserve(3);
    let mut custom = LocalVec::new();
    custom.resize(3, 0);
    custom.resize(0, 3);
    let mut other = LocalVec::new();
    custom.extend(other.drain(..));
    let _: Vec<_> = other.drain(..).collect();
    let _: Vec<Vec<u16>> = vec![Vec::with_capacity(5); 3];
    let _: Vec<_> = std::vec![Rc::new(7u16); 3];
    let _: Vec<Vec<u16>> = std::vec![Vec::with_capacity(5); 1];
    let _: Vec<Vec<u16>> = std::vec![Vec::with_capacity(5); n];
    let _: Vec<_> = std::vec![7u16; 3];
    let mut capacity = Vec::with_capacity(5);
    capacity.push(6u16);
    let mut mismatch = Vec::<u16>::with_capacity(7);
    mismatch.resize(6, 0);
    let mut already_reserved = Vec::<u16>::with_capacity(3);
    already_reserved.reserve(4);
    let mut from = std::vec![5u16; 2];
    let mut into = std::vec![8u16; 2];
    into.extend(from.drain(1..));
    let _: Vec<_> = into.drain(1..).collect();
}
fn main() {}
"""

SITES = {
    "vec_init_then_push": (4, 5),
    "reserve_after_initialization": (7, 5),
    "vec_resize_to_zero": (10, 5),
    "slow_vector_initialization": (11, 22),
    "repeat_vec_with_capacity": (13, 28),
    "rc_clone_in_vec_init": (14, 21),
    "useless_vec": (15, 14),
    "extend_with_drain": (18, 5),
    "drain_collect": (19, 21),
}
NAMES = {"clippy::" + name for name in SITES}


def expected(level=None):
    return Counter(
        Finding("clippy::" + name, "main.rs", line, column,
                level or ("error" if name == "vec_resize_to_zero" else "warning"))
        for name, (line, column) in SITES.items()
    )


def directive(kind):
    return "#![" + kind + "(" + ", ".join(sorted(NAMES)) + ")]"


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory)
        root = package(folder)
        original = SOURCE
        escalated = SOURCE.replace("fn as_slice", directive("deny") + "\nfn as_slice")
        suppressed = SOURCE.replace("fn as_slice", directive("allow") + "\nfn as_slice")
        edited = original.replace("with_capacity(5); 3", "with_capacity(5); 1")
        original_reference = driver(folder, original, NAMES)
        escalated_reference = driver(folder, escalated, NAMES)
        suppressed_reference = driver(folder, suppressed, NAMES)
        edited_reference = driver(folder, edited, NAMES)
        require("pinned driver sites", expected(), locations(original_reference))
        require("pinned driver denied sites",
                Counter(Finding(site.lint, site.path, site.line + 1, site.column, site.level)
                        for site in expected("error")),
                locations(escalated_reference))
        require("pinned driver suppressed sites", Counter(), locations(suppressed_reference))
        require("pinned driver edited sites",
                Counter({site: count for site, count in expected().items()
                         if site.lint != "clippy::repeat_vec_with_capacity"}),
                locations(edited_reference))
        initial_report = check(root, original, NAMES, original_reference)
        check(root, escalated, NAMES, escalated_reference)
        check(root, suppressed, NAMES, suppressed_reference)
        edited_report = check(root, edited, NAMES, edited_reference)
        edits(root, (original, initial_report), (edited, edited_report))
    print("Nine pinned vector diagnostics match before edit, after edit, and after reversal.")


if __name__ == "__main__":
    main()
