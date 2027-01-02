"""Compare direct standard map indexing with a same-spelled local receiver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import require
from rule_controls import check, driver, edits, package, primary_ranges

NAME = "clippy::indexing_slicing"
SOURCE = """#![warn(clippy::indexing_slicing)]
use std::collections::HashMap;
fn imported(m: HashMap<String, usize>) -> usize { m["key"] }
#[deny(clippy::indexing_slicing)]
fn qualified(m: std::collections::HashMap<String, usize>) -> usize { m["key"] }
fn slice(v: &[u8], i: usize) -> u8 { v[i] }
fn safe(m: HashMap<String, usize>) -> Option<usize> { m.get("key").copied() }
#[allow(clippy::indexing_slicing)]
fn quiet(m: HashMap<String, usize>) -> usize { m["key"] }
mod custom {
    pub struct HashMap<K, V>(pub K, pub V);
    impl std::ops::Index<&str> for HashMap<String, usize> {
        type Output = usize;
        fn index(&self, _: &str) -> &usize { &self.1 }
    }
}
fn other(m: custom::HashMap<String, usize>) -> usize { m["key"] }
fn main() {}
"""
EDIT = SOURCE.replace("use std::collections::HashMap;", "use custom::HashMap;").replace(
    "fn safe(m: HashMap", "fn safe(m: std::collections::HashMap")


def compare(folder, root, source, lines, compat):
    spans = Counter()
    expected = driver(folder, source, {NAME}, primary_ranges=spans)
    require("driver sites", Counter(lines), Counter(site.line for site, _ in expected.elements()))
    report = check(root, source, {NAME}, expected, messages=True, clippy=compat)
    require("primary ranges", spans, primary_ranges(report, {NAME}))
    return report


with TemporaryDirectory(dir="scratch") as tmp:
    folder = Path(tmp).resolve()
    root = package(folder)
    for compat in (False, True):
        original = compare(folder, root, SOURCE, [3, 5, 6], compat)
        changed = compare(folder, root, EDIT, [5, 6], compat)
        edits(root, (SOURCE, original), (EDIT, changed), clippy=compat)
