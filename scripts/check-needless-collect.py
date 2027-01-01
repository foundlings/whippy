"""Compare immediate standard-collection consumers with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding
from rule_controls import check, driver, edits, locations, package, require

NAMES = {"clippy::needless_collect"}
SITES = (
    ("Vec length", "let vec_len = sample.iter().collect::<Vec<_>>().len();"),
    ("Vec empty", "let vec_empty = sample.iter().collect::<Vec<_>>().is_empty();"),
    ("Vec contains", "let vec_contains = sample.iter().collect::<Vec<_>>().contains(&&1);"),
    ("Vec index", "let vec_index = sample.iter().collect::<Vec<_>>()[1];"),
    ("HashMap empty", "let hash_map_empty = sample.iter().map(|x| (x, x)).collect::<HashMap<_, _>>().is_empty();"),
    ("BTreeMap empty", "let btree_map_empty = sample.iter().map(|x| (x, x)).collect::<BTreeMap<_, _>>().is_empty();"),
    ("LinkedList length", "let list_len = sample.iter().collect::<LinkedList<_>>().len();"),
    ("LinkedList empty", "let list_empty = sample.iter().collect::<LinkedList<_>>().is_empty();"),
    ("LinkedList contains reference", "let list_contains_ref = sample.iter().cloned().collect::<LinkedList<_>>().contains(&1);"),
    ("LinkedList contains double reference", "let list_contains_double_ref = sample.iter().collect::<LinkedList<_>>().contains(&&1);"),
    ("BinaryHeap length", "let heap_len = sample.iter().collect::<BinaryHeap<_>>().len();"),
    ("BinaryHeap empty", "let heap_empty = sample.iter().collect::<BinaryHeap<_>>().is_empty();"),
    ("HashSet empty", "let set_empty = sample.iter().collect::<HashSet<_>>().is_empty();"),
    ("HashSet contains", "let set_contains = sample.iter().collect::<HashSet<_>>().contains(&&0);"),
)

SOURCE = """#![allow(dead_code, unused_variables)]
#![warn(clippy::needless_collect)]
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, LinkedList};
struct CustomCollection<'a>(Vec<&'a i32>);
impl<'a> FromIterator<&'a i32> for CustomCollection<'a> {
    fn from_iter<I: IntoIterator<Item = &'a i32>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}
impl CustomCollection<'_> { fn len(&self) -> usize { self.0.len() } }
fn controls(sample: &[i32], mut ys: HashSet<i32>) {
    let vec_len = sample.iter().collect::<Vec<_>>().len();
    let vec_empty = sample.iter().collect::<Vec<_>>().is_empty();
    let vec_contains = sample.iter().collect::<Vec<_>>().contains(&&1);
    let vec_index = sample.iter().collect::<Vec<_>>()[1];
    let hash_map_empty = sample.iter().map(|x| (x, x)).collect::<HashMap<_, _>>().is_empty();
    let btree_map_empty = sample.iter().map(|x| (x, x)).collect::<BTreeMap<_, _>>().is_empty();
    let list_len = sample.iter().collect::<LinkedList<_>>().len();
    let list_empty = sample.iter().collect::<LinkedList<_>>().is_empty();
    let list_contains_ref = sample.iter().cloned().collect::<LinkedList<_>>().contains(&1);
    let list_contains_double_ref = sample.iter().collect::<LinkedList<_>>().contains(&&1);
    let heap_len = sample.iter().collect::<BinaryHeap<_>>().len();
    let heap_empty = sample.iter().collect::<BinaryHeap<_>>().is_empty();
    let set_empty = sample.iter().collect::<HashSet<_>>().is_empty();
    let set_contains = sample.iter().collect::<HashSet<_>>().contains(&&0);

    let _ = sample.iter().map(|x| ys.remove(x)).collect::<Vec<_>>().contains(&true);
    let _ = ["", ""].into_iter().collect::<String>().is_empty();
    let _ = sample.iter().map(|x| (x, x)).collect::<HashMap<_, _>>().len();
    let _ = sample.iter().map(|x| (x, x)).collect::<BTreeMap<_, _>>().len();
    let _ = sample.iter().collect::<HashSet<_>>().len();
    let _ = sample.iter().collect::<BTreeSet<_>>().len();
    let _ = (1..3).collect::<Vec<i32>>()[..];
    let _ = sample.iter().copied().collect::<Vec<i32>>().is_empty();
    let _ = sample.iter().collect::<CustomCollection<'_>>().len();
}
trait Deferred<'scope>: Iterator<Item = fn()> {}
fn consume_dynamic(iterator: &mut dyn for<'scope> Deferred<'scope>) {
    let _ = iterator.collect::<Vec<_>>().is_empty();
}
fn main() {}
"""
SUPPRESSED = SOURCE.replace(
    "#![warn(clippy::needless_collect)]",
    "#![allow(clippy::needless_collect)]",
)
ESCALATED = SOURCE.replace(
    "#![warn(clippy::needless_collect)]",
    "#![deny(clippy::needless_collect)]",
)
EDITED = SOURCE.replace(
    "let vec_len = sample.iter().collect::<Vec<_>>().len();",
    "let vec_len = sample.iter().count();",
)


def pinned(text, sites):
    expected = Counter()
    for _, anchor in sites:
        index = text.index("collect", text.index(anchor))
        line = text.count("\n", 0, index) + 1
        column = index - text.rfind("\n", 0, index)
        expected[Finding("clippy::needless_collect", "main.rs", line, column, "warning")] += 1
    return expected


def severity_control(level):
    attribute = {
        "default": "",
        "all": "#![warn(clippy::all)]\n",
        "nursery": "#![warn(clippy::nursery)]\n",
        "allow": "#![allow(clippy::needless_collect)]\n",
        "warn": "#![warn(clippy::needless_collect)]\n",
        "deny": "#![deny(clippy::needless_collect)]\n",
    }[level]
    text = (
        attribute
        + "#![allow(dead_code, unused_variables)]\n"
        + "fn controls(sample: &[i32]) { let _ = sample.iter().collect::<Vec<_>>().len(); }\n"
        + "fn main() {}\n"
    )
    expected_level = "error" if level == "deny" else "warning"
    expected = pinned(text, (("Vec length", "sample.iter().collect::<Vec<_>>().len()"),))
    if level in {"default", "all", "allow"}:
        expected.clear()
    else:
        expected = Counter({site._replace(level=expected_level): count for site, count in expected.items()})
    return text, expected


def main():
    with TemporaryDirectory(prefix="whippy-needless-collect-") as directory:
        temporary = Path(directory)
        rust = temporary / "driver"
        rust.mkdir()
        root = package(temporary)
        reference = driver(rust, SOURCE, NAMES)
        require("14 exact pinned sites", pinned(SOURCE, SITES), locations(reference))
        quiet = driver(rust, SUPPRESSED, NAMES)
        require("driver suppression", Counter(), locations(quiet))
        denied = driver(rust, ESCALATED, NAMES)
        expected_errors = Counter({
            finding._replace(level="error"): count
            for finding, count in pinned(ESCALATED, SITES).items()
        })
        require("driver escalation", expected_errors, locations(denied))
        edited_reference = driver(rust, EDITED, NAMES)
        require("edited exact sites", pinned(EDITED, SITES[1:]), locations(edited_reference))
        initial = check(root, SOURCE, NAMES, reference)
        check(root, SUPPRESSED, NAMES, quiet)
        check(root, ESCALATED, NAMES, denied)
        changed = check(root, EDITED, NAMES, edited_reference)
        edits(root, (SOURCE, initial), (EDITED, changed))
        for clippy in (False, True):
            check(root, SOURCE, NAMES, reference, clippy=clippy)
            check(root, SUPPRESSED, NAMES, quiet, clippy=clippy)
            check(root, ESCALATED, NAMES, denied, clippy=clippy)
            check(root, EDITED, NAMES, edited_reference, clippy=clippy)
            edits(root, (SOURCE, initial), (EDITED, changed), clippy=clippy)
        for level in ("default", "all", "nursery", "allow", "warn", "deny"):
            text, expected = severity_control(level)
            reference = driver(rust, text, NAMES)
            require(f"pinned {level} level", expected, locations(reference))
            check(root, text, NAMES, reference)
            check(root, text, NAMES, reference, clippy=True)
    print("14 immediate collection consumers and six default/group/level controls")


if __name__ == "__main__":
    main()
