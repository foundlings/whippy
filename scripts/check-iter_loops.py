"""Compare conservative written iterator checks with original Clippy controls."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

NAMES = [
    "clippy::manual_pop_if",
    "clippy::manual_retain",
    "clippy::manual_memcpy",
    "clippy::needless_range_loop",
    "clippy::into_iter_on_ref",
    "clippy::explicit_counter_loop",
    "clippy::manual_filter_map",
    "clippy::manual_find",
    "clippy::manual_contains",
]
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::manual_pop_if, clippy::manual_retain, clippy::manual_memcpy,
    clippy::needless_range_loop, clippy::into_iter_on_ref, clippy::explicit_counter_loop,
    clippy::manual_filter_map, clippy::manual_find, clippy::manual_contains)]
fn pop_if(mut values: Vec<i32>) { if values.last().is_some_and(|x| *x > 0) { values.pop().unwrap(); } }
fn retain(mut values: Vec<i32>) -> Vec<i32> { values = values.into_iter().filter(|x| *x > 0).collect(); values }
fn memcpy(src: &[i32], dst: &mut [i32]) { for i in 0..src.len() { dst[i] = src[i]; } }
fn range(values: &[i32]) { for i in 0..values.len() { let _ = values[i]; } }
fn into_ref(values: Vec<i32>) { let _ = (&values).into_iter().count(); }
fn counter(values: &[i32]) { let mut i = 0; for _ in values { i += 1; } }
fn maybe(x: i32) -> Option<i32> { Some(x) }
fn filter_map(values: &[i32]) -> Vec<i32> { values.iter().filter(|x| maybe(**x).is_some()).map(|x| maybe(*x).unwrap()).collect() }
fn find(values: &[i32]) -> Option<&i32> { for x in values { if *x > 0 { return Some(x); } } None }
fn contains(values: &[i32], needle: i32) -> bool { values.iter().any(|x| *x == needle) }
fn quiet(values: &[i32]) { for value in values { let _ = value; } }
fn main() {}
'''

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    expected = Counter()
    reference = driver(folder, SOURCE, NAMES, paired_primary=("clippy::manual_pop_if", Counter()))
    expected = reference
    found = locations(expected)
    require("original driver emits one site per assigned lint", 9, len(found))
    print("original driver lint counts:", sorted((name, sum(site.lint == name for site in found)) for name in NAMES))
    report = check(root, SOURCE, NAMES, expected)
    print("original driver locations:", sorted((s.lint, s.line, s.column, s.level, count) for s, count in expected.items()))
    print("baseline Whippy locations:", sorted((s.lint, s.line, s.column, s.level, count) for s, count in locations(report).items() if s.lint in NAMES))
