"""Check manual_pop_if against pinned fixtures and independent Rust controls."""
import os
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

NAME = "clippy::manual_pop_if"
FIXTURES = (
    Path("corpus/clippy/ui/manual_pop_if.rs"),
    Path("corpus/clippy/ui/manual_pop_if_unfixable.rs"),
)
AUTHORED = r'''#![allow(dead_code, unused_must_use)]
#![warn(clippy::manual_pop_if)]
fn authored(mut values: Vec<i32>, mut deque: std::collections::VecDeque<i32>) {
    if values.last().is_some_and(|value| *value > 0) { values.pop().unwrap(); }
    if let Some(value) = values.last() { if *value > 0 { values.pop().expect("value"); } }
    if let Some(value) = values.last() && *value > 0 { unsafe { values.pop().unwrap_unchecked() }; }
    if deque.back().map(|value| *value > 0).unwrap_or(false) { deque.pop_back().unwrap(); }
}
fn quiet(mut values: Vec<i32>, mut other: Vec<i32>) {
    if values.last().is_some_and(|value| *value > 0) { other.pop().unwrap(); }
    if values.last().map(|value| *value > 0).unwrap_or(true) { values.pop().unwrap(); }
    if values.last().map(|value| *value + 1).unwrap_or(0) > 0 { values.pop().unwrap(); }
    let _ = if values.last().is_some_and(|value| *value > 0) { values.pop().unwrap() } else { 0 };
}
#[clippy::msrv = "1.85"]
fn old(mut values: Vec<i32>) { if values.last().is_some_and(|value| *value > 0) { values.pop().unwrap(); } }
fn main() {}
'''


def changed_once(source):
    original = "vec.last().is_some_and(|x| *x > 2)"
    replacement = "vec.is_empty()"
    changed = source.replace(original, replacement, 1)
    if changed == source:
        original = "values.last().is_some_and(|value| *value > 0)"
        replacement = "values.is_empty()"
        changed = source.replace(original, replacement, 1)
    if changed == source:
        raise ValueError("expected original positive control to edit")
    return changed


def compare(root, folder, source, expected, label):
    for clippy in (False, True):
        report = check(root, source, [NAME], expected, messages=True, clippy=clippy)
        edited_source = changed_once(source)
        edited_expected = driver(folder, edited_source, [NAME],
                                 paired_primary=(NAME, {}), companion_count=1)
        require(f"edited site count in {label}", locations(expected).total() - 1,
                locations(edited_expected).total())
        edited_report = check(root, edited_source, [NAME], edited_expected,
                              messages=True, clippy=clippy)
        edits(root, (source, report), (edited_source, edited_report), clippy=clippy)


os.environ.setdefault("RUSTC_BOOTSTRAP", "1")
with TemporaryDirectory(dir="scratch") as directory:
    base = Path(directory).resolve()
    root = package(base)
    for fixture in FIXTURES:
        source = fixture.read_text()
        companions = {}
        original = driver(base, source, [NAME], paired_primary=(NAME, companions),
                          companion_count=1)
        expected_count = 28 if fixture.name == "manual_pop_if.rs" else 17
        require(f"pinned sites in {fixture.name}", expected_count, locations(original).total())
        require(f"one pinned pop companion per site in {fixture.name}",
                expected_count, sum(companions.values()))
        compare(root, base, source, original, fixture.name)
        print(f"{fixture.name}: exact starts, one companion, both profiles and served reversal")

    authored_expected = driver(base, AUTHORED, [NAME], paired_primary=(NAME, {}),
                               companion_count=1)
    require("independent authored positives", 4, locations(authored_expected).total())
    compare(root, base, AUTHORED, authored_expected, "authored controls")
    print("authored forms and quiet controls matched in both profiles")
