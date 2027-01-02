"""Require proof of a safe accessor before reporting a stale indexing expectation."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package, primary_ranges

STALE = "unfulfilled_lint_expectations"
INDEX = "clippy::indexing_slicing"
NAMES = {STALE, INDEX}
SOURCE = """#![allow(dead_code)]
#![deny(clippy::indexing_slicing)]
#[expect(clippy::indexing_slicing)]
fn front(data: &[u8]) -> Option<&u8> { data.first() }
#[deny(unfulfilled_lint_expectations)]
#[expect(clippy::indexing_slicing)]
fn nth(data: &[u8], i: usize) -> Option<&u8> { data.get(i) }
#[expect(clippy::indexing_slicing)]
fn at(data: &[u8], i: usize) -> u8 { data[i] }
#[allow(clippy::indexing_slicing)]
fn allowed(data: &[u8]) -> Option<&u8> { data.first() }
#[allow(unfulfilled_lint_expectations)]
#[expect(clippy::indexing_slicing)]
fn quiet(data: &[u8]) -> Option<&u8> { data.first() }
fn main() {}
"""
EDITED = SOURCE.replace("Option<&u8> { data.get(i) }", "u8 { data[i] }")
EXPECTED = Counter([Finding(STALE, "main.rs", 3, 10, "warning"),
                    Finding(STALE, "main.rs", 6, 10, "error")])

with TemporaryDirectory(prefix="whippy-index-expect-") as tmp:
    folder = Path(tmp)
    root = package(folder)
    states = []
    for text, expected in ((SOURCE, EXPECTED), (EDITED, Counter(
            [Finding(STALE, "main.rs", 3, 10, "warning")]))):
        spans = Counter()
        reference = driver(folder, text, NAMES, primary_ranges=spans)
        require("pending targets", expected, locations(reference))
        states.append((text, reference, spans))
    for compat in (False, True):
        reports = []
        for text, reference, spans in states:
            result = check(root, text, NAMES, reference, messages=True, clippy=compat)
            require("expectation spans", spans, primary_ranges(result, NAMES))
            reports.append((text, result))
        edits(root, *reports, clippy=compat)
    print("Safe slice methods, fulfilled indexing, allow, suppression and served reversals matched")
