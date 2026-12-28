"""Compare stable slice sorting with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

NAME = "clippy::stable_sort_primitive"
SOURCE = """#![allow(dead_code)]
#![warn(clippy::stable_sort_primitive)]
type Score = u16;
struct Manual;
impl Manual { fn sort(&mut self) {} }
fn scores(scores: &mut [Score]) {
    scores.sort();
}
fn borrowed(words: &[&str]) {
    let mut labels: Vec<&str> = words.iter().copied().collect();
    labels.sort();
}
#[deny(clippy::stable_sort_primitive)]
fn composite(pairs: &mut [(char, [bool; 2])]) {
    pairs.sort();
}
fn arrays() {
    let mut numbers = [5, 1, 9];
    numbers.sort();
    numbers.sort_unstable();
    numbers.sort_by_key(|x| x % 2);
}
fn preserve(manual: &mut Manual, strings: &mut [String], rich: &mut [(u8, String)],
            borrowed: &mut [&u8], arrays: &mut [[String; 2]]) {
    manual.sort();
    strings.sort();
    rich.sort();
    borrowed.sort();
    arrays.sort();
}
#[allow(clippy::stable_sort_primitive)]
fn suppressed(x: &mut [char]) { x.sort(); }
fn main() { arrays(); }
"""
EDITED = SOURCE
for subject in ("scores", "labels", "numbers", "pairs"):
    EDITED = EDITED.replace(f"{subject}.sort()", f"{subject}.sort_unstable()")
EXPECTED = Counter(Finding(NAME, "main.rs", line, 5, level)
                   for line, level in [(7, "warning"), (11, "warning"),
                                       (15, "error"), (19, "warning")])

with TemporaryDirectory(prefix="whippy-primitive-sort-") as directory:
    reference = Path(directory)
    root = package(reference)
    initial = driver(reference, SOURCE, {NAME})
    changed = driver(reference, EDITED, {NAME})
    require("primitive slice and composite sorts", EXPECTED, locations(initial))
    require("switch to unstable sort", Counter(), locations(changed))
    for compat in (False, True):
        first = check(root, SOURCE, {NAME}, initial, clippy=compat)
        second = check(root, EDITED, {NAME}, changed, clippy=compat)
        edits(root, (SOURCE, first), (EDITED, second), clippy=compat)
    print("Four primitive sorts match with alias, element, custom method and reversal controls.")
