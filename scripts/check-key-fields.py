"""Compare mutable collection key fields with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from project_edits import scan_groups
from rule_controls import check, driver, edits, locations, package, primary_ranges

LINT = "clippy::mutable_key_type"
NAMES = {LINT}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::mutable_key_type)]
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::AtomicUsize;
struct AtomicField { value: AtomicUsize }
struct CellField(Cell<u8>);
struct RefCellField { value: RefCell<u8> }
struct PlainField { value: u8 }
struct PointerField { value: *const Cell<u8> }
struct Wrapper<T>(T);
struct AtomicLookalike { value: atomic::AtomicUsize }
mod atomic { pub struct AtomicUsize; }
type AliasedKey = AtomicField;
fn keys(
    _: HashMap<AtomicField, usize>,
    _: HashMap<Cell<u8>, usize>,
    _: HashSet<CellField>,
    _: HashMap<(PlainField, RefCellField), usize>,
    _: HashSet<AliasedKey>,
    _: HashMap<PlainField, AtomicField>,
    _: HashSet<PointerField>,
    _: HashSet<*const AtomicField>,
    _: HashSet<AtomicLookalike>,
) {}
fn generic<T>(_: HashSet<Wrapper<T>>) {}
fn generic_tuple<T>(_: HashSet<(AtomicField, T)>, _: HashSet<T>) {}
fn returning() -> HashSet<AtomicField> {
    let local: HashSet<AtomicField> = HashSet::new();
    local
}
fn inferred() {
    let map = HashMap::<AtomicField, usize>::new();
    let set = HashSet::<(PlainField, CellField)>::new();
    drop((map, set));
}
fn main() {}
'''


def main():
    edited = SOURCE.replace("HashMap<AtomicField, usize>", "HashMap<PlainField, usize>", 1)
    edited = edited.replace("HashSet<CellField>", "HashSet<PlainField>", 1)
    edited = edited.replace("(PlainField, RefCellField)", "(PlainField, PlainField)")
    edited = edited.replace("HashSet<AliasedKey>", "HashSet<PlainField>")
    edited = edited.replace("HashMap::<AtomicField, usize>::new()", "HashMap::<PlainField, usize>::new()")
    edited = edited.replace("(PlainField, CellField)", "(PlainField, PlainField)")
    edited = edited.replace("HashSet<AtomicField>", "HashSet<PlainField>")
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        states = []
        for text in (SOURCE, edited):
            spans = Counter()
            suggestions = Counter()
            expected = driver(directory, text, NAMES, primary_ranges=spans,
                              suggestions=suggestions)
            if text == SOURCE:
                require("pinned key-field controls", 10, sum(locations(expected).values()))
            require("no machine suggestions", Counter(), suggestions)
            report = check(root, text, NAMES, expected, messages=True, clippy=True)
            require("no Whippy edits", Counter(), Counter(
                group for row in report["diagnostics"] if row["code"] == LINT
                for group in scan_groups(row, lambda path: path)))
            require("complete primary ranges", spans, primary_ranges(report, NAMES))
            states.append((text, report))
        edits(root, *states, clippy=True)
    print("mutable key field diagnostics and edit reversal matched pinned Clippy")


if __name__ == "__main__":
    main()
