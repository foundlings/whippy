"""Compare pinned standard empty-vector replacements and flat pairs."""
import argparse
from collections import Counter
from pathlib import Path
import tempfile

from edit_observations import compare_served
from nagz_differential import Finding, require
from rule_controls import BINARY, check, driver, locations, package

LINT = "clippy::mem_replace_with_default"
SOURCE = """#![allow(dead_code)]
use std::{collections::BinaryHeap, mem::replace};

fn vector(slot: &mut Vec<u8>) -> Vec<u8> {
    replace(slot, vec![]) // warn
}
fn pair(slot: &mut (Vec<u8>, BinaryHeap<u8>)) -> (Vec<u8>, BinaryHeap<u8>) {
    replace(slot, (vec![], BinaryHeap::new())) // warn
}
fn nonempty(slot: &mut Vec<u8>) -> Vec<u8> {
    replace(slot, vec![1])
}
fn nondefault_pair(slot: &mut (Vec<u8>, BinaryHeap<u8>)) -> (Vec<u8>, BinaryHeap<u8>) {
    replace(slot, (vec![], BinaryHeap::with_capacity(4)))
}
fn discarded(slot: &mut Vec<u8>) {
    replace(slot, vec![]);
}
#[clippy::msrv = "1.39"]
fn old(slot: &mut Vec<u8>) -> Vec<u8> {
    replace(slot, vec![])
}

mod shadow {
    macro_rules! vec { () => { Vec::with_capacity(7) } }

    pub fn direct(slot: &mut Vec<u8>) -> Vec<u8> {
        std::mem::replace(slot, vec![])
    }
}

fn main() {}
"""


def run(reference_only):
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        expected = driver(directory, SOURCE, {LINT})
        required = Counter(Finding(LINT, "main.rs", line, 5, "warning")
                           for line, text in enumerate(SOURCE.splitlines(), 1)
                           if text.endswith("// warn"))
        require("pinned default vector locations", required, locations(expected))
        changed = SOURCE.replace("replace(slot, vec![]) // warn", "replace(slot, vec![1])")
        changed = changed.replace("replace(slot, (vec![], BinaryHeap::new())) // warn",
                                  "replace(slot, (vec![1], BinaryHeap::new()))")
        edited = driver(directory, changed, {LINT})
        require("pinned nonempty edited locations", Counter(), locations(edited))
        if reference_only:
            return
        for compat in (False, True):
            before = check(root, SOURCE, {LINT}, expected, messages=True, clippy=compat)
            after = check(root, changed, {LINT}, edited, messages=True, clippy=compat)
            compare_served(BINARY, root, directory / "cache", root / "main.rs",
                           [(SOURCE, before), (changed, after), (SOURCE, before)], clippy=compat)
    print("Pinned standard empty vector diagnostics match in both profiles through reversal.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference-only", action="store_true")
    run(parser.parse_args().reference_only)
