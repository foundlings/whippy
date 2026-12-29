"""Check written map projections against independent pinned Clippy controls."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

NAME = "clippy::iter_kv_map"
NAMES = {NAME}
SOURCE = r'''#![allow(dead_code, unused_must_use, clippy::redundant_closure)]
#![warn(clippy::iter_kv_map)]
use std::collections::{BTreeMap, HashMap};
fn key<'a>((key, _): (&'a u32, &'a Vec<u32>)) -> &'a u32 { key }
fn controls(hash: HashMap<u32, Vec<u32>>, tree: BTreeMap<u32, Vec<u32>>) {
    let _ = hash.iter().map(|(key, _)| key);
    let _ = hash.iter().map(|(_, value)| value);
    let _ = hash.iter().map(|(key, _)| key + 1);
    let _ = hash.clone().into_iter().map(|(key, _)| key);
    let _ = tree.clone().into_iter().map(|(_, value)| value);
    let _ = hash.iter().map(|(key, _value)| key);
    let _ = tree.iter().map(|(_key, value)| value);
    let _ = hash.clone().into_iter().map(|(_, ref value)| value.len());
    let _ = tree.clone().into_iter().map(|(_, mut value)| { value.push(1); value });
    let _ = hash.iter().flat_map(|(key, _)| Some(*key));
    let _ = tree.iter().filter_map(|(_, value)| value.first());
    let _ = hash.clone().into_iter().flat_map(|(key, _)| Some(key));
    let _ = tree.clone().into_iter().filter_map(|(_, value)| value.first().copied());
    let _ = hash.iter().flat_map(|(_, value)| value.iter().map(|item| *item));
    let _ = hash.iter().flat_map(|(_, value)| value);
    let _ = hash.clone().into_iter().flat_map(|(_, value)| value);
    let _ = hash.iter().filter(|(_, value)| !value.is_empty()).map(|(key, _)| key);
    let _ = hash.iter().map(key);
    let _ = Custom.iter().map(|(_, value)| value);
    let _ = Custom.iter().filter_map(|(_, value)| Some(value));
}
#[clippy::msrv = "1.53"]
fn old_msrv(hash: HashMap<u32, u32>, tree: BTreeMap<u32, u32>) {
    let _ = hash.clone().into_iter().map(|(key, _)| key);
    let _ = tree.clone().into_iter().filter_map(|(_, value)| Some(value));
}
#[clippy::msrv = "1.54"]
fn current_msrv(hash: HashMap<u32, u32>) {
    let _ = hash.clone().into_iter().filter_map(|(key, _)| Some(key));
}
struct Custom;
struct CustomIter;
impl Custom { fn iter(self) -> CustomIter { CustomIter } }
impl Iterator for CustomIter {
    type Item = (u32, u32);
    fn next(&mut self) -> Option<Self::Item> { None }
}
impl CustomIter {
    fn map<F, O>(self, _: F) -> Self where F: FnMut((u32, u32)) -> O { self }
    fn filter_map<F, O>(self, _: F) -> Self where F: FnMut((u32, u32)) -> Option<O> { self }
}
fn main() {}
'''

POSITIVE = (
    "hash.iter().map(|(key, _)| key)",
    "hash.iter().map(|(_, value)| value)",
    "hash.iter().map(|(key, _)| key + 1)",
    "hash.clone().into_iter().map(|(key, _)| key)",
    "tree.clone().into_iter().map(|(_, value)| value)",
    "hash.iter().map(|(key, _value)| key)",
    "tree.iter().map(|(_key, value)| value)",
    "hash.clone().into_iter().map(|(_, ref value)| value.len())",
    "tree.clone().into_iter().map(|(_, mut value)| { value.push(1); value })",
    "hash.iter().flat_map(|(key, _)| Some(*key))",
    "tree.iter().filter_map(|(_, value)| value.first())",
    "hash.clone().into_iter().flat_map(|(key, _)| Some(key))",
    "tree.clone().into_iter().filter_map(|(_, value)| value.first().copied())",
    "hash.iter().flat_map(|(_, value)| value.iter().map(|item| *item))",
    "hash.iter().flat_map(|(_, value)| value)",
    "hash.clone().into_iter().flat_map(|(_, value)| value)",
    "hash.clone().into_iter().filter_map(|(key, _)| Some(key))",
)
REMOVED = POSITIVE[7]


def expected(source, expressions):
    findings = Counter()
    for expression in expressions:
        offset = source.index(expression)
        line = source.count("\n", 0, offset) + 1
        column = offset - source.rfind("\n", 0, offset)
        findings[Finding(NAME, "main.rs", line, column, "warning")] += 1
    return findings


def main():
    edited = SOURCE.replace(f"    let _ = {REMOVED};\n", "", 1)
    variants = ((SOURCE, POSITIVE), (edited, tuple(item for item in POSITIVE if item != REMOVED)))
    with TemporaryDirectory(prefix="whippy-iter-kv-map-") as folder:
        directory = Path(folder)
        root = package(directory)
        reports = []
        for source, expressions in variants:
            want = expected(source, expressions)
            reference = driver(directory, source, NAMES)
            require("pinned original driver sites", want, locations(reference))
            reports.append((source, want, reference))
        for clippy in (False, True):
            checked = [(source, check(root, source, NAMES, reference, clippy=clippy))
                       for source, _, reference in reports]
            edits(root, *checked, clippy=clippy)
        print("Pinned iter_kv_map positives, quiet controls, both profiles and served reversal matched")


if __name__ == "__main__":
    main()
