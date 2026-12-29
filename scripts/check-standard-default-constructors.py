"""Compare the standard replacement constructor list with pinned Clippy."""
import argparse
from collections import Counter
from pathlib import Path
import re
import tempfile

from edit_observations import compare_served
from nagz_differential import Finding, require
from rule_controls import BINARY, check, driver, locations, package

LINT = "clippy::mem_replace_with_default"
COLLECTIONS = (
    ("standard_string", "String", "String"),
    ("vector", "Vec<u8>", "Vec"),
    ("queue", "VecDeque<u8>", "VecDeque"),
    ("linked", "LinkedList<u8>", "LinkedList"),
    ("hash_map", "FastMap<u8, u8>", "FastMap"),
    ("tree_map", "BTreeMap<u8, u8>", "BTreeMap"),
    ("hash_set", "HashSet<u8>", "HashSet"),
    ("tree_set", "BTreeSet<u8>", "BTreeSet"),
    ("heap", "BinaryHeap<u8>", "BinaryHeap"),
)
HEADER = """#![allow(dead_code)]
use std::collections::{HashMap as FastMap, BTreeMap, HashSet, BTreeSet, VecDeque, LinkedList, BinaryHeap};
use std::mem::replace;
"""
QUIET = """
mod local {
    pub(super) struct HashMap(u8);
    impl HashMap {
        pub(super) fn new() -> Self { Self(1) }
    }
    impl Default for HashMap {
        fn default() -> Self { Self(0) }
    }
}

fn shadowed(slot: &mut local::HashMap) -> local::HashMap {
    replace(slot, local::HashMap::new())
}
fn capacity(slot: &mut Vec<u8>) -> Vec<u8> {
    replace(slot, Vec::with_capacity(7))
}
fn discarded(slot: &mut HashSet<u8>) {
    replace(slot, HashSet::new());
}
#[clippy::msrv = "1.39"]
fn old(slot: &mut HashSet<u8>) -> HashSet<u8> {
    replace(slot, HashSet::new())
}

fn main() {}
"""


def run(reference_only):
    source = HEADER + "".join(
        f"\nfn {name}(slot: &mut {ty}) -> {ty} {{\n"
        f"    replace(slot, {ctor}::new()) // warn\n}}\n"
        for name, ty, ctor in COLLECTIONS
    ) + QUIET
    changed = re.sub(r"replace\(slot, \w+::new\(\)\) // warn",
                     "std::mem::take(slot)", source)
    required = Counter(Finding(LINT, "main.rs", index, 5, "warning")
                       for index, line in enumerate(source.splitlines(), 1)
                       if line.endswith("// warn"))
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        expected = driver(directory, source, {LINT})
        require("pinned constructor locations", required, locations(expected))
        after_expected = driver(directory, changed, {LINT})
        require("pinned changed constructor locations", Counter(), locations(after_expected))
        if reference_only:
            return
        for compat in (False, True):
            before = check(root, source, {LINT}, expected, messages=True, clippy=compat)
            after = check(root, changed, {LINT}, after_expected, messages=True, clippy=compat)
            compare_served(BINARY, root, directory / "cache", root / "main.rs",
                           [(source, before), (changed, after), (source, before)], clippy=compat)
    print("All nine pinned standard constructor families match in both profiles.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference-only", action="store_true")
    run(parser.parse_args().reference_only)
