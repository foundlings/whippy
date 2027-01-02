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
fn shared(reply: &HashMap<String, usize>) -> usize { reply["notices"] }
#[deny(clippy::indexing_slicing)]
fn borrowed_qualified(m: &mut std::collections::HashMap<String, usize>) -> usize { m["mutable"] }
fn slice(v: &[u8], i: usize) -> u8 { v[i] }
fn safe(m: HashMap<String, usize>) -> Option<usize> { m.get("key").copied() }
#[allow(clippy::indexing_slicing)]
fn quiet(m: HashMap<String, usize>) -> usize { m["key"] }
#[allow(clippy::indexing_slicing)]
fn quiet_shared(m: &HashMap<String, usize>) -> usize { m["key"] }
mod custom {
    pub struct HashMap<K, V>(pub K, pub V);
    impl std::ops::Index<&str> for HashMap<String, usize> {
        type Output = usize;
        fn index(&self, _: &str) -> &usize { &self.1 }
    }
}
fn other(m: custom::HashMap<String, usize>) -> usize { m["key"] }
fn explicit(reply: &HashMap<String, usize>) -> usize { (*reply)["notices"] }
#[deny(clippy::indexing_slicing)]
fn explicit_mut(reply: &mut std::collections::HashMap<String, usize>) -> usize { (*reply)["notices"] }
#[allow(clippy::indexing_slicing)]
fn suppressed(reply: &HashMap<String, usize>) -> usize { (*reply)["notices"] }
fn main() {}
"""
EDIT = SOURCE.replace("use std::collections::HashMap;", "use custom::HashMap;").replace(
    "fn safe(m: HashMap", "fn safe(m: std::collections::HashMap"
)


SAFE = SOURCE.replace(
    '-> usize { (*reply)["notices"] }',
    '-> Option<usize> { reply.get("notices").copied() }', 1)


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
        original = compare(folder, root, SOURCE, [3, 5, 9, 23, 25], compat)
        changed = compare(folder, root, EDIT, [5, 9, 25], compat)
        edits(root, (SOURCE, original), (EDIT, changed), clippy=compat)
        safe = compare(folder, root, SAFE, [3, 5, 9, 25], compat)
        edits(root, (SOURCE, original), (SAFE, safe), clippy=compat)
